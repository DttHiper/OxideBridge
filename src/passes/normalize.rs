use crate::ir::*;
use crate::passes::symbols::SymbolTable;

/// Normalizes IR: lowers canonical C-style for loops, substitutes `Self`,
/// and converts `Enum::Variant(...)` StaticCalls into `Expr::EnumVariant`.
pub fn normalize_program(program: &mut Program, syms: &SymbolTable) {
    for item in &mut program.items {
        match item {
            Item::Function(f) => {
                normalize_stmts(&mut f.body, None, syms);
            }
            Item::Impl(imp) => {
                let target = imp.target.clone();
                for m in &mut imp.methods {
                    substitute_self_in_type(&mut m.return_type, &target);
                    for p in &mut m.params {
                        substitute_self_in_type(&mut p.ty, &target);
                    }
                    normalize_stmts(&mut m.body, Some(&target), syms);
                }
            }
            _ => {}
        }
    }
}

fn substitute_self_in_type(ty: &mut Type, target: &str) {
    match ty {
        Type::Named(n) if n == "Self" => *n = target.to_string(),
        Type::Vec(inner)
        | Type::Option(inner)
        | Type::UniquePtr(inner)
        | Type::BTreeSet(inner)
        | Type::HashSet(inner)
        | Type::Deque(inner)
        | Type::PriorityQueue(inner)
        | Type::Array(inner, _) => substitute_self_in_type(inner, target),
        Type::HashMap(k, v) | Type::BTreeMap(k, v) | Type::Result(k, v) => {
            substitute_self_in_type(k, target);
            substitute_self_in_type(v, target);
        }
        Type::Ref { inner, .. } => substitute_self_in_type(inner, target),
        Type::Tuple(tys) | Type::GenericNamed(_, tys) => {
            for t in tys {
                substitute_self_in_type(t, target);
            }
        }
        _ => {}
    }
}

fn normalize_stmts(stmts: &mut Vec<Stmt>, self_target: Option<&str>, syms: &SymbolTable) {
    for stmt in stmts.iter_mut() {
        normalize_stmt(stmt, self_target, syms);
    }
}

fn normalize_stmt(stmt: &mut Stmt, self_target: Option<&str>, syms: &SymbolTable) {
    match stmt {
        Stmt::VarDecl { ty, init, .. } => {
            if let Some(t) = self_target {
                substitute_self_in_type(ty, t);
            }
            if let Some(e) = init {
                normalize_expr(e, self_target, syms);
            }
        }
        Stmt::Assign { target, value, .. } => {
            normalize_expr(target, self_target, syms);
            normalize_expr(value, self_target, syms);
        }
        Stmt::ExprStmt(e) | Stmt::TailExpr(e) => normalize_expr(e, self_target, syms),
        Stmt::Return(Some(e)) => normalize_expr(e, self_target, syms),
        Stmt::If {
            cond,
            then_branch,
            else_branch,
        } => {
            normalize_expr(cond, self_target, syms);
            normalize_stmts(then_branch, self_target, syms);
            if let Some(eb) = else_branch {
                normalize_stmts(eb, self_target, syms);
            }
        }
        Stmt::IfLetSome {
            expr,
            then_branch,
            else_branch,
            ..
        } => {
            normalize_expr(expr, self_target, syms);
            normalize_stmts(then_branch, self_target, syms);
            if let Some(eb) = else_branch {
                normalize_stmts(eb, self_target, syms);
            }
        }
        Stmt::While { cond, body } => {
            normalize_expr(cond, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::WhileLetSome { expr, body, .. } => {
            normalize_expr(expr, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::Loop { body } => normalize_stmts(body, self_target, syms),
        Stmt::ForRange {
            start,
            end,
            step,
            body,
            ..
        } => {
            normalize_expr(start, self_target, syms);
            normalize_expr(end, self_target, syms);
            if let Some(st) = step {
                normalize_expr(st, self_target, syms);
            }
            normalize_stmts(body, self_target, syms);
        }
        Stmt::ForEach { iterable, body, .. } => {
            normalize_expr(iterable, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::ForCStyle {
            init,
            cond,
            step,
            body,
        } => {
            normalize_stmts(body, self_target, syms);
            if let Some(range_stmt) = try_lower_for_c_style(init, cond, step, body) {
                *stmt = range_stmt;
            }
        }
        Stmt::Match { expr, arms } => {
            normalize_expr(expr, self_target, syms);
            for arm in arms {
                if let Some(g) = &mut arm.guard {
                    normalize_expr(g, self_target, syms);
                }
                normalize_stmts(&mut arm.body, self_target, syms);
            }
        }
        Stmt::IfLet {
            expr,
            then_branch,
            else_branch,
            ..
        } => {
            normalize_expr(expr, self_target, syms);
            normalize_stmts(then_branch, self_target, syms);
            if let Some(eb) = else_branch {
                normalize_stmts(eb, self_target, syms);
            }
        }
        Stmt::ForEnumerate { iterable, body, .. } => {
            normalize_expr(iterable, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::ForRangeRev {
            start, end, body, ..
        } => {
            normalize_expr(start, self_target, syms);
            normalize_expr(end, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::Print { args, .. } => {
            for a in args {
                normalize_expr(a, self_target, syms);
            }
        }
        Stmt::Delete(e) | Stmt::DropInPlace(e) | Stmt::Throw(e) => {
            normalize_expr(e, self_target, syms);
        }
        Stmt::TryCatch {
            try_body,
            catch_body,
            extra_catches,
            ..
        } => {
            normalize_stmts(try_body, self_target, syms);
            normalize_stmts(catch_body, self_target, syms);
            for cc in extra_catches {
                normalize_stmts(&mut cc.body, self_target, syms);
            }
        }
        Stmt::TryResultMatch {
            try_body,
            catches,
            ..
        } => {
            normalize_stmts(try_body, self_target, syms);
            for cc in catches {
                normalize_stmts(&mut cc.body, self_target, syms);
            }
        }
        Stmt::IfLetDowncast { expr, body, .. } => {
            normalize_expr(expr, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::Block(body) => normalize_stmts(body, self_target, syms),
        Stmt::DoWhile { body, cond } => {
            normalize_stmts(body, self_target, syms);
            normalize_expr(cond, self_target, syms);
        }
        Stmt::DuffSwitch {
            expr,
            cases,
            while_cond,
        } => {
            normalize_expr(expr, self_target, syms);
            for (_, stmts) in cases {
                normalize_stmts(stmts, self_target, syms);
            }
            normalize_expr(while_cond, self_target, syms);
        }
        Stmt::StructuredBind { init, .. } => normalize_expr(init, self_target, syms),
        Stmt::StaticLocal { init, .. } | Stmt::CoYield(init) => {
            normalize_expr(init, self_target, syms);
        }
        Stmt::ForEachKV { iterable, body, .. } => {
            normalize_expr(iterable, self_target, syms);
            normalize_stmts(body, self_target, syms);
        }
        Stmt::Assert { cond } => normalize_expr(cond, self_target, syms),
        Stmt::AssertEq { left, right } | Stmt::AssertNe { left, right } => {
            normalize_expr(left, self_target, syms);
            normalize_expr(right, self_target, syms);
        }
        Stmt::LockGuard { .. }
        | Stmt::VaListInit(_)
        | Stmt::Return(None)
        | Stmt::Break
        | Stmt::Continue => {}
    }
}

fn try_lower_for_c_style(
    init: &Option<Box<Stmt>>,
    cond: &Option<Expr>,
    step: &Option<Box<Stmt>>,
    body: &[Stmt],
) -> Option<Stmt> {
    let (var, start) = match init.as_deref()? {
        Stmt::VarDecl {
            name,
            init: Some(s),
            ..
        } => (name.clone(), s.clone()),
        _ => return None,
    };

    let (end, inclusive) = match cond.as_ref()? {
        Expr::Binary {
            op: BinOp::Lt,
            left,
            right,
        } if matches!(left.as_ref(), Expr::Ident(id) if id == &var) => {
            ((**right).clone(), false)
        }
        Expr::Binary {
            op: BinOp::Le,
            left,
            right,
        } if matches!(left.as_ref(), Expr::Ident(id) if id == &var) => {
            ((**right).clone(), true)
        }
        _ => return None,
    };

    let is_unit_inc = match step.as_deref()? {
        Stmt::ExprStmt(Expr::IncDec {
            target,
            is_inc: true,
            ..
        }) if matches!(target.as_ref(), Expr::Ident(id) if id == &var) => true,
        Stmt::Assign {
            target: Expr::Ident(id),
            op: AssignOp::AddAssign,
            value: Expr::IntLit(1),
        } if id == &var => true,
        _ => false,
    };

    if !is_unit_inc {
        return None;
    }

    Some(Stmt::ForRange {
        var,
        start,
        end,
        inclusive,
        step: None,
        body: body.to_vec(),
    })
}

fn normalize_expr(expr: &mut Expr, self_target: Option<&str>, syms: &SymbolTable) {
    match expr {
        Expr::Binary { left, right, .. } => {
            normalize_expr(left, self_target, syms);
            normalize_expr(right, self_target, syms);
        }
        Expr::Unary { operand, .. } => normalize_expr(operand, self_target, syms),
        Expr::Cast { expr: inner, ty } => {
            normalize_expr(inner, self_target, syms);
            if let Some(t) = self_target {
                substitute_self_in_type(ty, t);
            }
        }
        Expr::Call { func, args } => {
            normalize_expr(func, self_target, syms);
            for a in args.iter_mut() {
                normalize_expr(a, self_target, syms);
            }
            // Fill default arguments if function has defaults
            if let Expr::Ident(fname) = func.as_ref() {
                if let Some(sig) = syms.functions.get(fname) {
                    if args.len() < sig.defaults.len() {
                        for idx in args.len()..sig.defaults.len() {
                            if let Some(def) = &sig.defaults[idx] {
                                args.push(def.clone());
                            }
                        }
                    }
                }
            }
        }
        Expr::MethodCall { receiver, args, .. } => {
            normalize_expr(receiver, self_target, syms);
            for a in args {
                normalize_expr(a, self_target, syms);
            }
        }
        Expr::StaticCall { ty, method, args } => {
            if ty == "Self" {
                if let Some(t) = self_target {
                    *ty = t.to_string();
                }
            }
            for a in args.iter_mut() {
                normalize_expr(a, self_target, syms);
            }
            // If `ty` is a known Enum, convert StaticCall to EnumVariant
            if syms.enums.contains_key(ty) {
                *expr = Expr::EnumVariant {
                    enum_name: ty.clone(),
                    variant: method.clone(),
                    args: args.clone(),
                };
            }
        }
        Expr::FieldAccess { object, .. } => normalize_expr(object, self_target, syms),
        Expr::Index { object, index } => {
            normalize_expr(object, self_target, syms);
            normalize_expr(index, self_target, syms);
        }
        Expr::StructLit { name, fields } => {
            if name == "Self" {
                if let Some(t) = self_target {
                    *name = t.to_string();
                }
            }
            for (_, v) in fields {
                normalize_expr(v, self_target, syms);
            }
        }
        Expr::VecLit { elements, repeat } => {
            for e in elements {
                normalize_expr(e, self_target, syms);
            }
            if let Some((val, cnt)) = repeat {
                normalize_expr(val, self_target, syms);
                normalize_expr(cnt, self_target, syms);
            }
        }
        Expr::TupleLit(elems) | Expr::Format { args: elems, .. } => {
            for e in elems {
                normalize_expr(e, self_target, syms);
            }
        }
        Expr::SomeExpr(inner) => normalize_expr(inner, self_target, syms),
        Expr::EnumVariant { args, .. } => {
            for a in args {
                normalize_expr(a, self_target, syms);
            }
        }
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            normalize_expr(cond, self_target, syms);
            normalize_expr(then_expr, self_target, syms);
            normalize_expr(else_expr, self_target, syms);
        }
        Expr::IncDec { target, .. } => normalize_expr(target, self_target, syms),
        Expr::New {
            args, placement, ..
        } => {
            for a in args {
                normalize_expr(a, self_target, syms);
            }
            if let Some(p) = placement {
                normalize_expr(p, self_target, syms);
            }
        }
        Expr::AddrOf(inner) | Expr::DynamicCast { expr: inner, .. } => {
            normalize_expr(inner, self_target, syms);
        }
        Expr::ArrowAccess { object, .. } => normalize_expr(object, self_target, syms),
        Expr::ArrowCall { receiver, args, .. } => {
            normalize_expr(receiver, self_target, syms);
            for a in args {
                normalize_expr(a, self_target, syms);
            }
        }
        Expr::Move(inner) | Expr::TupleGet { tuple: inner, .. } | Expr::VariantHolds { variant: inner, .. } | Expr::VariantGet { variant: inner, .. } => {
            normalize_expr(inner, self_target, syms);
        }
        Expr::ArrowMemberCall {
            object,
            member_fn,
            args,
        } => {
            normalize_expr(object, self_target, syms);
            normalize_expr(member_fn, self_target, syms);
            for a in args {
                normalize_expr(a, self_target, syms);
            }
        }
        Expr::Comma(a, b) => {
            normalize_expr(a, self_target, syms);
            normalize_expr(b, self_target, syms);
        }
        Expr::StreamWrite { stream, items } => {
            normalize_expr(stream, self_target, syms);
            for i in items {
                normalize_expr(i, self_target, syms);
            }
        }
        Expr::Lambda { body, .. } => normalize_stmts(body, self_target, syms),
        Expr::OkExpr(inner) | Expr::ErrExpr(inner) | Expr::Try(inner) | Expr::BoxNew(inner) => {
            normalize_expr(inner, self_target, syms);
        }
        Expr::StructVariantLit { fields, .. } => {
            for (_, v) in fields {
                normalize_expr(v, self_target, syms);
            }
        }
        Expr::MatchExpr { expr, arms } => {
            normalize_expr(expr, self_target, syms);
            for arm in arms {
                if let Some(g) = &mut arm.guard {
                    normalize_expr(g, self_target, syms);
                }
                normalize_stmts(&mut arm.body, self_target, syms);
            }
        }
        Expr::IfExpr {
            cond,
            then_branch,
            else_branch,
        } => {
            normalize_expr(cond, self_target, syms);
            normalize_stmts(then_branch, self_target, syms);
            normalize_stmts(else_branch, self_target, syms);
        }
        Expr::ArrayLit { elements, repeat } => {
            for e in elements {
                normalize_expr(e, self_target, syms);
            }
            if let Some((val, _)) = repeat {
                normalize_expr(val, self_target, syms);
            }
        }
        Expr::IntLit(_)
        | Expr::UIntLit(_, _)
        | Expr::FloatLit(_)
        | Expr::BoolLit(_)
        | Expr::CharLit(_)
        | Expr::StringLit(_)
        | Expr::Ident(_)
        | Expr::SelfRef
        | Expr::NoneExpr
        | Expr::NullPtr
        | Expr::SizeOf(_)
        | Expr::VaArg(_)
        | Expr::MemberPtr { .. }
        | Expr::StaticFieldRef { .. } => {}
    }
}
