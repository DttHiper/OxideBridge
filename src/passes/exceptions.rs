use crate::ir::*;
use std::collections::{HashMap, HashSet};

/// Lowers C++ `try / catch / throw` into idiomatic Rust `Result<T, OxideError>`,
/// `?` propagation, and `match` arms, while preserving `panic_any` / `catch_unwind`
/// for RAII placement-new stack-unwinding cases.
pub fn lower_exceptions_to_result(program: &mut Program) {
    if has_raii_unwinding_pattern(program) {
        return;
    }
    if !program_has_exceptions(program) {
        return;
    }

    let custom_err_names = collect_custom_exception_names(program);
    let mut throwing_fns: HashSet<String> = HashSet::new();

    // Fixed-point: find all functions/methods that throw uncaught or call throwing functions
    let mut changed = true;
    while changed {
        changed = false;
        for item in &program.items {
            match item {
                Item::Function(f) if f.name != "main" => {
                    if !throwing_fns.contains(&f.name)
                        && stmts_can_throw_uncaught(&f.body, &throwing_fns)
                    {
                        throwing_fns.insert(f.name.clone());
                        changed = true;
                    }
                }
                Item::Impl(imp) => {
                    for m in &imp.methods {
                        if !m.is_constructor
                            && m.operator_op.is_none()
                            && !throwing_fns.contains(&m.name)
                            && stmts_can_throw_uncaught(&m.body, &throwing_fns)
                        {
                            throwing_fns.insert(m.name.clone());
                            changed = true;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Rewrite functions and methods
    for item in &mut program.items {
        match item {
            Item::Function(f) => {
                let is_throwing = f.name != "main" && throwing_fns.contains(&f.name);
                rewrite_function_exceptions(f, is_throwing, &throwing_fns, &custom_err_names);
            }
            Item::Impl(imp) => {
                for m in &mut imp.methods {
                    let is_throwing = !m.is_constructor
                        && m.operator_op.is_none()
                        && throwing_fns.contains(&m.name);
                    rewrite_function_exceptions(m, is_throwing, &throwing_fns, &custom_err_names);
                }
            }
            _ => {}
        }
    }
}

fn has_raii_unwinding_pattern(program: &Program) -> bool {
    let drop_structs: HashSet<String> = program
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Struct(s) if s.destructor.is_some() => Some(s.name.clone()),
            _ => None,
        })
        .collect();

    for item in &program.items {
        if let Item::Impl(imp) = item {
            if drop_structs.contains(&imp.target) {
                for m in &imp.methods {
                    if m.is_constructor && stmts_contain_throw(&m.body) {
                        return true;
                    }
                }
            }
        }
        if let Item::Function(f) = item {
            if stmts_contain_placement_new(&f.body) {
                return true;
            }
        }
    }
    false
}

fn stmts_contain_throw(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::Throw(_) => true,
        Stmt::Block(b) | Stmt::Loop { body: b } | Stmt::While { body: b, .. } => {
            stmts_contain_throw(b)
        }
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            stmts_contain_throw(then_branch)
                || else_branch
                    .as_ref()
                    .is_some_and(|eb| stmts_contain_throw(eb))
        }
        _ => false,
    })
}

fn stmts_contain_placement_new(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::VarDecl { init: Some(e), .. }
        | Stmt::ExprStmt(e)
        | Stmt::TailExpr(e)
        | Stmt::Return(Some(e)) => expr_contains_placement_new(e),
        Stmt::Assign { target, value, .. } => {
            expr_contains_placement_new(target) || expr_contains_placement_new(value)
        }
        Stmt::TryCatch {
            try_body,
            catch_body,
            ..
        } => stmts_contain_placement_new(try_body) || stmts_contain_placement_new(catch_body),
        Stmt::Block(b) | Stmt::Loop { body: b } | Stmt::While { body: b, .. } => {
            stmts_contain_placement_new(b)
        }
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            stmts_contain_placement_new(then_branch)
                || else_branch
                    .as_ref()
                    .is_some_and(|eb| stmts_contain_placement_new(eb))
        }
        _ => false,
    })
}

fn expr_contains_placement_new(e: &Expr) -> bool {
    matches!(e, Expr::New { placement: Some(_), .. })
}

fn program_has_exceptions(program: &Program) -> bool {
    program.items.iter().any(|it| match it {
        Item::Function(f) => stmts_have_any_exception(&f.body),
        Item::Impl(imp) => imp.methods.iter().any(|m| stmts_have_any_exception(&m.body)),
        _ => false,
    })
}

fn stmts_have_any_exception(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::Throw(_) | Stmt::TryCatch { .. } => true,
        Stmt::Block(b)
        | Stmt::Loop { body: b }
        | Stmt::While { body: b, .. }
        | Stmt::ForRange { body: b, .. }
        | Stmt::ForEach { body: b, .. }
        | Stmt::ForCStyle { body: b, .. }
        | Stmt::DoWhile { body: b, .. } => stmts_have_any_exception(b),
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            stmts_have_any_exception(then_branch)
                || else_branch
                    .as_ref()
                    .is_some_and(|eb| stmts_have_any_exception(eb))
        }
        _ => false,
    })
}

fn collect_custom_exception_names(program: &Program) -> HashMap<String, &'static str> {
    let mut names = HashMap::new();
    for item in &program.items {
        if let Item::Struct(s) = item {
            let base_variant = s.bases.iter().find_map(|b| match b.name.as_str() {
                "runtime_error" => Some("RuntimeError"),
                "invalid_argument" => Some("InvalidArgument"),
                "out_of_range" => Some("OutOfRange"),
                "logic_error" => Some("LogicError"),
                "exception" => Some("Custom"),
                _ => None,
            });
            if let Some(variant) = base_variant {
                names.insert(s.name.clone(), variant);
            } else if s.name.ends_with("Error") || s.name.ends_with("Exception") {
                names.insert(s.name.clone(), "Custom");
            }
        }
    }
    names
}

fn stmts_can_throw_uncaught(stmts: &[Stmt], throwing_fns: &HashSet<String>) -> bool {
    for s in stmts {
        match s {
            Stmt::Throw(_) => return true,
            Stmt::TryCatch {
                catch_body,
                extra_catches,
                ..
            } => {
                if stmts_can_throw_uncaught(catch_body, throwing_fns) {
                    return true;
                }
                for cc in extra_catches {
                    if stmts_can_throw_uncaught(&cc.body, throwing_fns) {
                        return true;
                    }
                }
            }
            Stmt::VarDecl { init: Some(e), .. }
            | Stmt::ExprStmt(e)
            | Stmt::TailExpr(e)
            | Stmt::Return(Some(e)) => {
                if expr_calls_throwing(e, throwing_fns) {
                    return true;
                }
            }
            Stmt::Assign { target, value, .. } => {
                if expr_calls_throwing(target, throwing_fns)
                    || expr_calls_throwing(value, throwing_fns)
                {
                    return true;
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                if expr_calls_throwing(cond, throwing_fns)
                    || stmts_can_throw_uncaught(then_branch, throwing_fns)
                    || else_branch
                        .as_ref()
                        .is_some_and(|eb| stmts_can_throw_uncaught(eb, throwing_fns))
                {
                    return true;
                }
            }
            Stmt::While { cond, body } | Stmt::DoWhile { body, cond } => {
                if expr_calls_throwing(cond, throwing_fns)
                    || stmts_can_throw_uncaught(body, throwing_fns)
                {
                    return true;
                }
            }
            Stmt::Block(body)
            | Stmt::Loop { body }
            | Stmt::ForRange { body, .. }
            | Stmt::ForEach { body, .. }
            | Stmt::ForCStyle { body, .. } => {
                if stmts_can_throw_uncaught(body, throwing_fns) {
                    return true;
                }
            }
            Stmt::Print { args, .. } => {
                if args.iter().any(|a| expr_calls_throwing(a, throwing_fns)) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn expr_calls_throwing(expr: &Expr, throwing_fns: &HashSet<String>) -> bool {
    match expr {
        Expr::Call { func, args } => {
            if let Expr::Ident(n) = func.as_ref() {
                if throwing_fns.contains(n) {
                    return true;
                }
            }
            args.iter().any(|a| expr_calls_throwing(a, throwing_fns))
        }
        Expr::MethodCall {
            receiver,
            method,
            args,
        }
        | Expr::ArrowCall {
            receiver,
            method,
            args,
        } => {
            throwing_fns.contains(method)
                || expr_calls_throwing(receiver, throwing_fns)
                || args.iter().any(|a| expr_calls_throwing(a, throwing_fns))
        }
        Expr::Binary { left, right, .. } => {
            expr_calls_throwing(left, throwing_fns) || expr_calls_throwing(right, throwing_fns)
        }
        Expr::Unary { operand, .. }
        | Expr::Cast { expr: operand, .. }
        | Expr::SomeExpr(operand) => expr_calls_throwing(operand, throwing_fns),
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            expr_calls_throwing(cond, throwing_fns)
                || expr_calls_throwing(then_expr, throwing_fns)
                || expr_calls_throwing(else_expr, throwing_fns)
        }
        Expr::Index { object, index } => {
            expr_calls_throwing(object, throwing_fns) || expr_calls_throwing(index, throwing_fns)
        }
        _ => false,
    }
}

fn rewrite_function_exceptions(
    f: &mut FunctionDef,
    is_throwing: bool,
    throwing_fns: &HashSet<String>,
    custom_err_names: &HashMap<String, &'static str>,
) {
    let orig_ret = f.return_type.clone();
    if is_throwing {
        f.return_type = Type::Result(
            Box::new(orig_ret.clone()),
            Box::new(Type::Named("OxideError".to_string())),
        );
    }
    let outer_ret = f.return_type.clone();
    rewrite_stmts_exceptions(
        &mut f.body,
        is_throwing,
        false,
        &outer_ret,
        throwing_fns,
        custom_err_names,
    );

    if is_throwing && orig_ret == Type::Void {
        let ends_with_return = matches!(f.body.last(), Some(Stmt::Return(_)));
        if !ends_with_return {
            f.body.push(Stmt::Return(Some(Expr::OkExpr(Box::new(
                Expr::TupleLit(Vec::new()),
            )))));
        }
    }
}

fn stmts_have_return(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match s {
        Stmt::Return(_) => true,
        Stmt::Block(b)
        | Stmt::Loop { body: b }
        | Stmt::While { body: b, .. }
        | Stmt::ForRange { body: b, .. }
        | Stmt::ForEach { body: b, .. }
        | Stmt::ForCStyle { body: b, .. }
        | Stmt::DoWhile { body: b, .. } => stmts_have_return(b),
        Stmt::If {
            then_branch,
            else_branch,
            ..
        } => {
            stmts_have_return(then_branch)
                || else_branch
                    .as_ref()
                    .is_some_and(|eb| stmts_have_return(eb))
        }
        _ => false,
    })
}

fn rewrite_stmts_exceptions(
    stmts: &mut Vec<Stmt>,
    in_result_fn: bool,
    in_try_closure: bool,
    outer_ret_ty: &Type,
    throwing_fns: &HashSet<String>,
    custom_err_names: &HashMap<String, &'static str>,
) {
    let mut i = 0;
    while i < stmts.len() {
        let mut s = stmts[i].clone();
        match &mut s {
            Stmt::Throw(expr) => {
                let err_val = throw_expr_to_oxide_error(expr, custom_err_names);
                if in_try_closure || in_result_fn {
                    stmts[i] = Stmt::Return(Some(Expr::ErrExpr(Box::new(err_val))));
                }
            }
            Stmt::Return(opt) => {
                if let Some(e) = opt {
                    rewrite_expr_calls(
                        e,
                        in_result_fn || in_try_closure,
                        throwing_fns,
                    );
                }
                if in_try_closure {
                    let inner = match opt.take() {
                        Some(v) => {
                            if in_result_fn {
                                Expr::OkExpr(Box::new(v))
                            } else {
                                v
                            }
                        }
                        None => {
                            let unit = Expr::TupleLit(Vec::new());
                            if in_result_fn {
                                Expr::OkExpr(Box::new(unit))
                            } else {
                                unit
                            }
                        }
                    };
                    *opt = Some(Expr::OkExpr(Box::new(Expr::SomeExpr(Box::new(inner)))));
                } else if in_result_fn {
                    let inner = opt.take().unwrap_or_else(|| Expr::TupleLit(Vec::new()));
                    *opt = Some(Expr::OkExpr(Box::new(inner)));
                }
                stmts[i] = s;
            }
            Stmt::TryCatch {
                try_body,
                catch_type,
                catch_var,
                catch_body,
                extra_catches,
            } => {
                let mut tb = std::mem::take(try_body);
                let has_early = stmts_have_return(&tb);
                let early_ret_ty = if has_early {
                    Some(outer_ret_ty.clone())
                } else {
                    None
                };
                rewrite_stmts_exceptions(
                    &mut tb,
                    in_result_fn,
                    true,
                    outer_ret_ty,
                    throwing_fns,
                    custom_err_names,
                );

                let mut catches = Vec::new();
                let mut cb = std::mem::take(catch_body);
                rewrite_stmts_exceptions(
                    &mut cb,
                    in_result_fn,
                    false,
                    outer_ret_ty,
                    throwing_fns,
                    custom_err_names,
                );
                catches.push(CatchClause {
                    ty: catch_type.clone(),
                    var: catch_var.clone(),
                    body: cb,
                });
                for cc in extra_catches.iter_mut() {
                    let mut body = std::mem::take(&mut cc.body);
                    rewrite_stmts_exceptions(
                        &mut body,
                        in_result_fn,
                        false,
                        outer_ret_ty,
                        throwing_fns,
                        custom_err_names,
                    );
                    catches.push(CatchClause {
                        ty: cc.ty.clone(),
                        var: cc.var.clone(),
                        body,
                    });
                }

                stmts[i] = Stmt::TryResultMatch {
                    try_body: tb,
                    early_ret_ty,
                    catches,
                };
            }
            Stmt::VarDecl { init: Some(e), .. }
            | Stmt::ExprStmt(e)
            | Stmt::TailExpr(e) => {
                rewrite_expr_calls(e, in_result_fn || in_try_closure, throwing_fns);
                stmts[i] = s;
            }
            Stmt::Assign { target, value, .. } => {
                rewrite_expr_calls(target, in_result_fn || in_try_closure, throwing_fns);
                rewrite_expr_calls(value, in_result_fn || in_try_closure, throwing_fns);
                stmts[i] = s;
            }
            Stmt::Print { args, .. } => {
                for a in args {
                    rewrite_expr_calls(a, in_result_fn || in_try_closure, throwing_fns);
                }
                stmts[i] = s;
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                rewrite_expr_calls(cond, in_result_fn || in_try_closure, throwing_fns);
                rewrite_stmts_exceptions(
                    then_branch,
                    in_result_fn,
                    in_try_closure,
                    outer_ret_ty,
                    throwing_fns,
                    custom_err_names,
                );
                if let Some(eb) = else_branch {
                    rewrite_stmts_exceptions(
                        eb,
                        in_result_fn,
                        in_try_closure,
                        outer_ret_ty,
                        throwing_fns,
                        custom_err_names,
                    );
                }
                stmts[i] = s;
            }
            Stmt::While { cond, body } | Stmt::DoWhile { body, cond } => {
                rewrite_expr_calls(cond, in_result_fn || in_try_closure, throwing_fns);
                rewrite_stmts_exceptions(
                    body,
                    in_result_fn,
                    in_try_closure,
                    outer_ret_ty,
                    throwing_fns,
                    custom_err_names,
                );
                stmts[i] = s;
            }
            Stmt::Block(body)
            | Stmt::Loop { body }
            | Stmt::ForRange { body, .. }
            | Stmt::ForEach { body, .. }
            | Stmt::ForCStyle { body, .. } => {
                rewrite_stmts_exceptions(
                    body,
                    in_result_fn,
                    in_try_closure,
                    outer_ret_ty,
                    throwing_fns,
                    custom_err_names,
                );
                stmts[i] = s;
            }
            _ => {}
        }
        i += 1;
    }
}

fn rewrite_expr_calls(
    expr: &mut Expr,
    use_try: bool,
    throwing_fns: &HashSet<String>,
) {
    match expr {
        Expr::Call { func, args } => {
            for a in args.iter_mut() {
                rewrite_expr_calls(a, use_try, throwing_fns);
            }
            if let Expr::Ident(n) = func.as_ref() {
                if throwing_fns.contains(n) {
                    let inner = expr.clone();
                    *expr = if use_try {
                        Expr::Try(Box::new(inner))
                    } else {
                        Expr::MethodCall {
                            receiver: Box::new(inner),
                            method: "expect".to_string(),
                            args: vec![Expr::StringLit("unhandled OxideError".to_string())],
                        }
                    };
                }
            }
        }
        Expr::MethodCall {
            receiver,
            method,
            args,
        }
        | Expr::ArrowCall {
            receiver,
            method,
            args,
        } => {
            rewrite_expr_calls(receiver, use_try, throwing_fns);
            for a in args.iter_mut() {
                rewrite_expr_calls(a, use_try, throwing_fns);
            }
            if throwing_fns.contains(method) {
                let inner = expr.clone();
                *expr = if use_try {
                    Expr::Try(Box::new(inner))
                } else {
                    Expr::MethodCall {
                        receiver: Box::new(inner),
                        method: "expect".to_string(),
                        args: vec![Expr::StringLit("unhandled OxideError".to_string())],
                    }
                };
            }
        }
        Expr::Binary { left, right, .. } => {
            rewrite_expr_calls(left, use_try, throwing_fns);
            rewrite_expr_calls(right, use_try, throwing_fns);
        }
        Expr::Unary { operand, .. }
        | Expr::Cast { expr: operand, .. }
        | Expr::SomeExpr(operand) => rewrite_expr_calls(operand, use_try, throwing_fns),
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            rewrite_expr_calls(cond, use_try, throwing_fns);
            rewrite_expr_calls(then_expr, use_try, throwing_fns);
            rewrite_expr_calls(else_expr, use_try, throwing_fns);
        }
        Expr::Index { object, index } => {
            rewrite_expr_calls(object, use_try, throwing_fns);
            rewrite_expr_calls(index, use_try, throwing_fns);
        }
        _ => {}
    }
}

fn throw_expr_to_oxide_error(
    expr: &Expr,
    custom_err_names: &HashMap<String, &'static str>,
) -> Expr {
    let to_string_arg = |e: &Expr| -> Expr {
        Expr::StaticCall {
            ty: "String".to_string(),
            method: "from".to_string(),
            args: vec![e.clone()],
        }
    };
    match expr {
        Expr::StaticCall { ty, method, args } if ty == "std" => {
            let variant = match method.as_str() {
                "runtime_error" => "RuntimeError",
                "invalid_argument" => "InvalidArgument",
                "out_of_range" => "OutOfRange",
                "logic_error" => "LogicError",
                _ => "Other",
            };
            let msg = args
                .first()
                .map(to_string_arg)
                .unwrap_or_else(|| Expr::StringLit(method.clone()));
            Expr::EnumVariant {
                enum_name: "OxideError".to_string(),
                variant: variant.to_string(),
                args: vec![msg],
            }
        }
        Expr::StaticCall { ty, method, args }
            if method == "new" && custom_err_names.contains_key(ty) =>
        {
            let variant = custom_err_names.get(ty).copied().unwrap_or("Custom");
            let msg = args
                .first()
                .map(to_string_arg)
                .unwrap_or_else(|| Expr::StringLit(ty.clone()));
            Expr::EnumVariant {
                enum_name: "OxideError".to_string(),
                variant: variant.to_string(),
                args: vec![msg],
            }
        }
        Expr::Call { func, args } => {
            if let Expr::Ident(name) = func.as_ref() {
                let variant = match name.as_str() {
                    "runtime_error" => "RuntimeError",
                    "invalid_argument" => "InvalidArgument",
                    "out_of_range" => "OutOfRange",
                    "logic_error" => "LogicError",
                    n => custom_err_names.get(n).copied().unwrap_or("Custom"),
                };
                let msg = args
                    .first()
                    .map(to_string_arg)
                    .unwrap_or_else(|| Expr::StringLit(name.clone()));
                return Expr::EnumVariant {
                    enum_name: "OxideError".to_string(),
                    variant: variant.to_string(),
                    args: vec![msg],
                };
            }
            Expr::EnumVariant {
                enum_name: "OxideError".to_string(),
                variant: "Other".to_string(),
                args: vec![to_string_arg(expr)],
            }
        }
        other => Expr::EnumVariant {
            enum_name: "OxideError".to_string(),
            variant: "Other".to_string(),
            args: vec![to_string_arg(other)],
        },
    }
}
