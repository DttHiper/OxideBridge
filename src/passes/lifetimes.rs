use crate::ir::*;
use std::collections::HashSet;

/// Infers zero-copy borrowed types (`&str`, `&[T]`), explicit `'a` lifetimes,
/// and `Cow<'a, str>` returns for read-only C++ parameters (`const std::string&`,
/// `std::string_view`, `const std::vector<T>&`, `std::span<const T>`).
pub fn infer_zero_copy_and_lifetimes(program: &mut Program) {
    let poly_roots: HashSet<String> = program
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Struct(s) => s.poly_root.clone(),
            _ => None,
        })
        .collect();

    for item in &mut program.items {
        match item {
            Item::Function(f) => {
                if f.name != "main"
                    && !f.is_variadic
                    && !f.is_c_variadic
                    && !f.is_extern
                    && !f.is_test
                    && f.operator_op.is_none()
                {
                    process_fn(f);
                }
            }
            Item::Impl(imp) => {
                if poly_roots.contains(&imp.target) {
                    continue;
                }
                for m in &mut imp.methods {
                    if !m.is_constructor
                        && !m.is_virtual
                        && !m.is_override
                        && m.operator_op.is_none()
                        && m.conv_target.is_none()
                    {
                        process_fn(m);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CandidateKind {
    Str,
    Slice,
}

fn classify_param(ty: &Type) -> Option<(CandidateKind, Type)> {
    match ty {
        Type::Ref {
            inner,
            mutable: false,
        } => match inner.as_ref() {
            Type::String => Some((CandidateKind::Str, Type::StrSlice { lifetime: None })),
            Type::Vec(el) => Some((
                CandidateKind::Slice,
                Type::Slice {
                    inner: el.clone(),
                    mutable: false,
                    lifetime: None,
                },
            )),
            _ => None,
        },
        Type::StrSlice { .. } => Some((CandidateKind::Str, ty.clone())),
        Type::Slice { mutable: false, .. } => Some((CandidateKind::Slice, ty.clone())),
        _ => None,
    }
}

fn process_fn(f: &mut FunctionDef) {
    let mut upgraded_str_params: Vec<String> = Vec::new();
    let mut upgraded_slice_params: Vec<String> = Vec::new();

    for p in &mut f.params {
        if p.mutable {
            continue;
        }
        let Some((kind, new_ty)) = classify_param(&p.ty) else {
            continue;
        };
        if !is_param_safe_for_zero_copy(&f.body, &p.name, kind) {
            continue;
        }
        p.ty = new_ty;
        match kind {
            CandidateKind::Str => upgraded_str_params.push(p.name.clone()),
            CandidateKind::Slice => upgraded_slice_params.push(p.name.clone()),
        }
    }

    // Check return type for `const std::string&` / `std::string_view` / `const std::vector<T>&` / `std::span<const T>`
    let ret_is_borrowed = match &f.return_type {
        Type::Ref {
            inner,
            mutable: false,
        } => {
            if **inner == Type::String {
                f.return_type = Type::StrSlice { lifetime: None };
                true
            } else if let Type::Vec(el) = inner.as_ref() {
                f.return_type = Type::Slice {
                    inner: el.clone(),
                    mutable: false,
                    lifetime: None,
                };
                true
            } else {
                false
            }
        }
        Type::StrSlice { .. } | Type::Slice { mutable: false, .. } => true,
        _ => false,
    };

    // Check for Cow<'a, str> opportunity: returns owned String, has at least one &str param,
    // and body has both a direct borrowed param return AND an owned String return.
    if f.return_type == Type::String && !upgraded_str_params.is_empty() {
        let mut borrowed_ret_param: Option<String> = None;
        let mut has_owned_ret = false;
        inspect_string_returns(
            &f.body,
            &upgraded_str_params,
            &mut borrowed_ret_param,
            &mut has_owned_ret,
        );
        if let Some(bparam) = borrowed_ret_param {
            if has_owned_ret {
                let lt = "'a".to_string();
                if !f.lifetime_params.contains(&lt) {
                    f.lifetime_params.push(lt.clone());
                }
                for p in &mut f.params {
                    if p.name == bparam {
                        p.ty = Type::StrSlice {
                            lifetime: Some(lt.clone()),
                        };
                    }
                }
                f.return_type = Type::Cow {
                    inner: Box::new(Type::StrSlice { lifetime: None }),
                    lifetime: Some(lt),
                };
                rewrite_cow_returns(&mut f.body, &bparam);
                return;
            }
        }
    }

    // If return type is borrowed (&str / &[T]) and there are >= 2 borrowed params,
    // annotate with explicit `'a` lifetime.
    if ret_is_borrowed {
        let borrowed_count = f
            .params
            .iter()
            .filter(|p| {
                matches!(
                    p.ty,
                    Type::StrSlice { .. } | Type::Slice { .. } | Type::Ref { .. }
                )
            })
            .count();
        if borrowed_count >= 2 {
            let lt = "'a".to_string();
            if !f.lifetime_params.contains(&lt) {
                f.lifetime_params.push(lt.clone());
            }
            for p in &mut f.params {
                match &mut p.ty {
                    Type::StrSlice { lifetime } | Type::Slice { lifetime, .. } => {
                        *lifetime = Some(lt.clone());
                    }
                    _ => {}
                }
            }
            match &mut f.return_type {
                Type::StrSlice { lifetime } | Type::Slice { lifetime, .. } => {
                    *lifetime = Some(lt);
                }
                _ => {}
            }
        }
    }
}

fn is_param_safe_for_zero_copy(stmts: &[Stmt], name: &str, kind: CandidateKind) -> bool {
    for s in stmts {
        match s {
            Stmt::Assign { target, value, .. } => {
                if expr_roots_at(target, name) || !expr_safe(value, name, kind) {
                    return false;
                }
            }
            Stmt::VarDecl { init: Some(e), .. }
            | Stmt::ExprStmt(e)
            | Stmt::TailExpr(e)
            | Stmt::Return(Some(e)) => {
                if !expr_safe(e, name, kind) {
                    return false;
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                if !expr_safe(cond, name, kind)
                    || !is_param_safe_for_zero_copy(then_branch, name, kind)
                    || else_branch
                        .as_ref()
                        .is_some_and(|eb| !is_param_safe_for_zero_copy(eb, name, kind))
                {
                    return false;
                }
            }
            Stmt::While { cond, body } | Stmt::DoWhile { body, cond } => {
                if !expr_safe(cond, name, kind)
                    || !is_param_safe_for_zero_copy(body, name, kind)
                {
                    return false;
                }
            }
            Stmt::ForRange {
                start,
                end,
                body,
                ..
            } => {
                if !expr_safe(start, name, kind)
                    || !expr_safe(end, name, kind)
                    || !is_param_safe_for_zero_copy(body, name, kind)
                {
                    return false;
                }
            }
            Stmt::ForEach { iterable, body, .. } => {
                if !expr_safe(iterable, name, kind)
                    || !is_param_safe_for_zero_copy(body, name, kind)
                {
                    return false;
                }
            }
            Stmt::ForCStyle {
                init,
                cond,
                step,
                body,
            } => {
                if init
                    .as_ref()
                    .is_some_and(|i| !is_param_safe_for_zero_copy(&[(**i).clone()], name, kind))
                    || cond.as_ref().is_some_and(|c| !expr_safe(c, name, kind))
                    || step
                        .as_ref()
                        .is_some_and(|st| !is_param_safe_for_zero_copy(&[(**st).clone()], name, kind))
                    || !is_param_safe_for_zero_copy(body, name, kind)
                {
                    return false;
                }
            }
            Stmt::Block(body) | Stmt::Loop { body } => {
                if !is_param_safe_for_zero_copy(body, name, kind) {
                    return false;
                }
            }
            Stmt::Print { args, .. } => {
                if args.iter().any(|a| !expr_safe(a, name, kind)) {
                    return false;
                }
            }
            Stmt::TryCatch {
                try_body,
                catch_body,
                ..
            } => {
                if !is_param_safe_for_zero_copy(try_body, name, kind)
                    || !is_param_safe_for_zero_copy(catch_body, name, kind)
                {
                    return false;
                }
            }
            Stmt::TryResultMatch {
                try_body,
                catches,
                ..
            } => {
                if !is_param_safe_for_zero_copy(try_body, name, kind)
                    || catches
                        .iter()
                        .any(|c| !is_param_safe_for_zero_copy(&c.body, name, kind))
                {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

fn expr_roots_at(expr: &Expr, name: &str) -> bool {
    match expr {
        Expr::Ident(n) => n == name,
        Expr::FieldAccess { object, .. } | Expr::Index { object, .. } => {
            expr_roots_at(object, name)
        }
        _ => false,
    }
}

fn expr_safe(expr: &Expr, name: &str, kind: CandidateKind) -> bool {
    match expr {
        Expr::Move(inner) | Expr::AddrOf(inner) => !expr_roots_at(inner, name),
        Expr::Index { object, index } => {
            if kind == CandidateKind::Str && expr_roots_at(object, name) {
                return false;
            }
            expr_safe(object, name, kind) && expr_safe(index, name, kind)
        }
        Expr::MethodCall {
            receiver,
            method,
            args,
        } => {
            if expr_roots_at(receiver, name)
                && matches!(
                    method.as_str(),
                    "push"
                        | "push_back"
                        | "push_front"
                        | "push_str"
                        | "pop"
                        | "pop_back"
                        | "clear"
                        | "insert"
                        | "erase"
                        | "remove"
                        | "sort"
                        | "reverse"
                        | "append"
                )
            {
                return false;
            }
            expr_safe(receiver, name, kind) && args.iter().all(|a| expr_safe(a, name, kind))
        }
        Expr::Binary { left, right, .. } => {
            expr_safe(left, name, kind) && expr_safe(right, name, kind)
        }
        Expr::Unary { operand, .. }
        | Expr::Cast { expr: operand, .. }
        | Expr::SomeExpr(operand) => expr_safe(operand, name, kind),
        Expr::Call { func, args } => {
            expr_safe(func, name, kind) && args.iter().all(|a| expr_safe(a, name, kind))
        }
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            expr_safe(cond, name, kind)
                && expr_safe(then_expr, name, kind)
                && expr_safe(else_expr, name, kind)
        }
        _ => true,
    }
}

fn inspect_string_returns(
    stmts: &[Stmt],
    str_params: &[String],
    borrowed_param: &mut Option<String>,
    has_owned_ret: &mut bool,
) {
    for s in stmts {
        match s {
            Stmt::Return(Some(e)) | Stmt::TailExpr(e) => {
                if let Expr::Ident(n) = e {
                    if str_params.iter().any(|p| p == n) {
                        *borrowed_param = Some(n.clone());
                        continue;
                    }
                }
                *has_owned_ret = true;
            }
            Stmt::If {
                then_branch,
                else_branch,
                ..
            } => {
                inspect_string_returns(then_branch, str_params, borrowed_param, has_owned_ret);
                if let Some(eb) = else_branch {
                    inspect_string_returns(eb, str_params, borrowed_param, has_owned_ret);
                }
            }
            Stmt::Block(b) | Stmt::Loop { body: b } | Stmt::While { body: b, .. } => {
                inspect_string_returns(b, str_params, borrowed_param, has_owned_ret);
            }
            _ => {}
        }
    }
}

fn rewrite_cow_returns(stmts: &mut [Stmt], borrowed_param: &str) {
    for s in stmts.iter_mut() {
        match s {
            Stmt::Return(Some(e)) | Stmt::TailExpr(e) => {
                let is_borrowed = matches!(e, Expr::Ident(n) if n == borrowed_param);
                let inner = e.clone();
                if is_borrowed {
                    *e = Expr::StaticCall {
                        ty: "Cow".to_string(),
                        method: "Borrowed".to_string(),
                        args: vec![inner],
                    };
                } else {
                    let owned_inner = match inner {
                        Expr::StringLit(lit) => Expr::StaticCall {
                            ty: "String".to_string(),
                            method: "from".to_string(),
                            args: vec![Expr::StringLit(lit)],
                        },
                        other => other,
                    };
                    *e = Expr::StaticCall {
                        ty: "Cow".to_string(),
                        method: "Owned".to_string(),
                        args: vec![owned_inner],
                    };
                }
            }
            Stmt::If {
                then_branch,
                else_branch,
                ..
            } => {
                rewrite_cow_returns(then_branch, borrowed_param);
                if let Some(eb) = else_branch {
                    rewrite_cow_returns(eb, borrowed_param);
                }
            }
            Stmt::Block(b) | Stmt::Loop { body: b } | Stmt::While { body: b, .. } => {
                rewrite_cow_returns(b, borrowed_param);
            }
            _ => {}
        }
    }
}
