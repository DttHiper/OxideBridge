use crate::ir::*;
use crate::passes::symbols::SymbolTable;
use std::collections::HashSet;

const MUTATING_METHODS: &[&str] = &[
    "push",
    "push_back",
    "push_front",
    "push_str",
    "pop",
    "pop_back",
    "pop_front",
    "sort",
    "reverse",
    "clear",
    "insert",
    "erase",
    "remove",
    "swap",
    "fill",
    "append",
    "next",
];

/// Marks `VarDecl.mutable = true` and `Param.mutable = true` for C++ -> Rust
/// whenever a variable is mutated in its function/method body.
pub fn infer_mutability(program: &mut Program, syms: &SymbolTable) {
    for item in &mut program.items {
        match item {
            Item::Function(f) => mark_fn_mutability(f, syms),
            Item::Impl(imp) => {
                for m in &mut imp.methods {
                    mark_fn_mutability(m, syms);
                }
            }
            _ => {}
        }
    }
}

fn mark_fn_mutability(func: &mut FunctionDef, syms: &SymbolTable) {
    let mut mutated = HashSet::new();
    collect_mutations_in_stmts(&func.body, syms, &mut mutated);
    for p in &mut func.params {
        if !matches!(p.ty, Type::Ref { .. }) && mutated.contains(&p.name) {
            p.mutable = true;
        }
    }
    apply_mutations_in_stmts(&mut func.body, &mutated);
}

fn root_ident(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Ident(s) => Some(s.as_str()),
        Expr::FieldAccess { object, .. }
        | Expr::ArrowAccess { object, .. }
        | Expr::Index { object, .. }
        | Expr::AddrOf(object) => root_ident(object),
        Expr::Unary {
            op: UnaryOp::Ref | UnaryOp::MutRef,
            operand,
        } => root_ident(operand),
        _ => None,
    }
}

fn collect_mutations_in_stmts(stmts: &[Stmt], syms: &SymbolTable, mutated: &mut HashSet<String>) {
    for stmt in stmts {
        match stmt {
            Stmt::VarDecl { init: Some(e), .. } => collect_mutations_in_expr(e, syms, mutated),
            Stmt::Assign { target, value, .. } => {
                if let Some(name) = root_ident(target) {
                    mutated.insert(name.to_string());
                }
                collect_mutations_in_expr(target, syms, mutated);
                collect_mutations_in_expr(value, syms, mutated);
            }
            Stmt::ExprStmt(e) | Stmt::TailExpr(e) => collect_mutations_in_expr(e, syms, mutated),
            Stmt::Return(Some(e)) => collect_mutations_in_expr(e, syms, mutated),
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                collect_mutations_in_expr(cond, syms, mutated);
                collect_mutations_in_stmts(then_branch, syms, mutated);
                if let Some(eb) = else_branch {
                    collect_mutations_in_stmts(eb, syms, mutated);
                }
            }
            Stmt::IfLetSome {
                expr,
                then_branch,
                else_branch,
                ..
            } => {
                collect_mutations_in_expr(expr, syms, mutated);
                collect_mutations_in_stmts(then_branch, syms, mutated);
                if let Some(eb) = else_branch {
                    collect_mutations_in_stmts(eb, syms, mutated);
                }
            }
            Stmt::While { cond, body } => {
                collect_mutations_in_expr(cond, syms, mutated);
                collect_mutations_in_stmts(body, syms, mutated);
            }
            Stmt::WhileLetSome { expr, body, .. } => {
                collect_mutations_in_expr(expr, syms, mutated);
                collect_mutations_in_stmts(body, syms, mutated);
            }
            Stmt::Loop { body } => collect_mutations_in_stmts(body, syms, mutated),
            Stmt::ForRange {
                start,
                end,
                step,
                body,
                ..
            } => {
                collect_mutations_in_expr(start, syms, mutated);
                collect_mutations_in_expr(end, syms, mutated);
                if let Some(s) = step {
                    collect_mutations_in_expr(s, syms, mutated);
                }
                collect_mutations_in_stmts(body, syms, mutated);
            }
            Stmt::ForEach { iterable, body, .. } => {
                collect_mutations_in_expr(iterable, syms, mutated);
                collect_mutations_in_stmts(body, syms, mutated);
            }
            Stmt::ForCStyle {
                init,
                cond,
                step,
                body,
            } => {
                if let Some(i) = init {
                    collect_mutations_in_stmts(&[(**i).clone()], syms, mutated);
                }
                if let Some(c) = cond {
                    collect_mutations_in_expr(c, syms, mutated);
                }
                if let Some(s) = step {
                    collect_mutations_in_stmts(&[(**s).clone()], syms, mutated);
                }
                collect_mutations_in_stmts(body, syms, mutated);
            }
            Stmt::Match { expr, arms } => {
                collect_mutations_in_expr(expr, syms, mutated);
                for arm in arms {
                    collect_mutations_in_stmts(&arm.body, syms, mutated);
                }
            }
            Stmt::Print { args, .. } => {
                for a in args {
                    collect_mutations_in_expr(a, syms, mutated);
                }
            }
            Stmt::TryCatch {
                try_body,
                catch_body,
                extra_catches,
                ..
            } => {
                collect_mutations_in_stmts(try_body, syms, mutated);
                collect_mutations_in_stmts(catch_body, syms, mutated);
                for cc in extra_catches {
                    collect_mutations_in_stmts(&cc.body, syms, mutated);
                }
            }
            Stmt::TryResultMatch {
                try_body,
                catches,
                ..
            } => {
                collect_mutations_in_stmts(try_body, syms, mutated);
                for cc in catches {
                    collect_mutations_in_stmts(&cc.body, syms, mutated);
                }
            }
            Stmt::IfLetDowncast { expr, body, .. } => {
                collect_mutations_in_expr(expr, syms, mutated);
                collect_mutations_in_stmts(body, syms, mutated);
            }
            Stmt::Delete(e) | Stmt::DropInPlace(e) | Stmt::Throw(e) => {
                collect_mutations_in_expr(e, syms, mutated);
            }
            Stmt::Block(body) => collect_mutations_in_stmts(body, syms, mutated),
            Stmt::DoWhile { body, cond } => {
                collect_mutations_in_stmts(body, syms, mutated);
                collect_mutations_in_expr(cond, syms, mutated);
            }
            Stmt::DuffSwitch {
                expr,
                cases,
                while_cond,
            } => {
                collect_mutations_in_expr(expr, syms, mutated);
                for (_, stmts) in cases {
                    collect_mutations_in_stmts(stmts, syms, mutated);
                }
                collect_mutations_in_expr(while_cond, syms, mutated);
            }
            Stmt::StructuredBind { init, .. }
            | Stmt::StaticLocal { init, .. }
            | Stmt::CoYield(init) => {
                collect_mutations_in_expr(init, syms, mutated);
            }
            Stmt::ForEachKV { iterable, body, .. } => {
                collect_mutations_in_expr(iterable, syms, mutated);
                collect_mutations_in_stmts(body, syms, mutated);
            }
            _ => {}
        }
    }
}

fn collect_mutations_in_expr(expr: &Expr, syms: &SymbolTable, mutated: &mut HashSet<String>) {
    match expr {
        Expr::IncDec { target, .. } => {
            if let Some(name) = root_ident(target) {
                mutated.insert(name.to_string());
            }
        }
        Expr::MethodCall {
            receiver,
            method,
            args,
        } => {
            let is_mutating_method = MUTATING_METHODS.contains(&method.as_str())
                || syms
                    .methods
                    .iter()
                    .any(|((_, m), sig)| m == method && sig.receiver == Receiver::MutRef);
            if is_mutating_method {
                if let Some(name) = root_ident(receiver) {
                    mutated.insert(name.to_string());
                }
            }
            for ((_, m), sig) in &syms.methods {
                if m == method {
                    for (param_ty, arg) in sig.params.iter().zip(args.iter()) {
                        if matches!(
                            param_ty,
                            Type::Ref { mutable: true, .. } | Type::RawPtr { mutable: true, .. }
                        ) {
                            if let Some(name) = root_ident(arg) {
                                mutated.insert(name.to_string());
                            }
                        }
                    }
                }
            }
            collect_mutations_in_expr(receiver, syms, mutated);
            for a in args {
                collect_mutations_in_expr(a, syms, mutated);
            }
        }
        Expr::Call { func, args } => {
            if let Expr::Ident(fname) = func.as_ref() {
                if let Some(sig) = syms.functions.get(fname) {
                    for (param_ty, arg) in sig.params.iter().zip(args.iter()) {
                        if matches!(
                            param_ty,
                            Type::Ref { mutable: true, .. } | Type::RawPtr { mutable: true, .. }
                        ) {
                            if let Some(name) = root_ident(arg) {
                                mutated.insert(name.to_string());
                            }
                        }
                    }
                }
            }
            for a in args {
                collect_mutations_in_expr(a, syms, mutated);
            }
        }
        Expr::StaticCall { ty, method, args } => {
            if ty == "std"
                && (method == "sort" || method == "reverse" || method == "iota")
            {
                for a in args {
                    if let Expr::MethodCall { receiver, .. } = a {
                        if let Some(name) = root_ident(receiver) {
                            mutated.insert(name.to_string());
                        }
                    }
                }
            } else if ty == "std" && method == "swap" {
                for a in args {
                    if let Some(name) = root_ident(a) {
                        mutated.insert(name.to_string());
                    }
                }
            }
            for a in args {
                collect_mutations_in_expr(a, syms, mutated);
            }
        }
        Expr::Binary { op, left, right } => {
            if *op == BinOp::Shr && matches!(left.as_ref(), Expr::Ident(n) if n == "cin") {
                if let Some(name) = root_ident(right) {
                    mutated.insert(name.to_string());
                }
            }
            collect_mutations_in_expr(left, syms, mutated);
            collect_mutations_in_expr(right, syms, mutated);
        }
        Expr::Unary { operand, .. } | Expr::Cast { expr: operand, .. } | Expr::SomeExpr(operand) => {
            collect_mutations_in_expr(operand, syms, mutated);
        }
        Expr::Index { object, index } => {
            collect_mutations_in_expr(object, syms, mutated);
            collect_mutations_in_expr(index, syms, mutated);
        }
        Expr::StreamWrite { stream, items } => {
            if let Some(name) = root_ident(stream) {
                mutated.insert(name.to_string());
            }
            for i in items {
                collect_mutations_in_expr(i, syms, mutated);
            }
        }
        Expr::Move(inner) => {
            if let Some(name) = root_ident(inner) {
                mutated.insert(name.to_string());
            }
            collect_mutations_in_expr(inner, syms, mutated);
        }
        Expr::Lambda {
            captures, body, ..
        } => {
            for c in captures {
                if c.by_ref {
                    mutated.insert(c.name.clone());
                }
            }
            collect_mutations_in_stmts(body, syms, mutated);
        }
        Expr::AddrOf(inner) => {
            if let Some(name) = root_ident(inner) {
                mutated.insert(name.to_string());
            }
            collect_mutations_in_expr(inner, syms, mutated);
        }
        Expr::New {
            args, placement, ..
        } => {
            if let Some(buf) = placement {
                if let Some(name) = root_ident(buf) {
                    mutated.insert(name.to_string());
                }
            }
            for a in args {
                collect_mutations_in_expr(a, syms, mutated);
            }
        }
        Expr::ArrowCall {
            receiver,
            method,
            args,
        } => {
            if let Some(name) = root_ident(receiver) {
                mutated.insert(name.to_string());
            }
            for ((_, m), sig) in &syms.methods {
                if m == method {
                    for (param_ty, arg) in sig.params.iter().zip(args.iter()) {
                        if matches!(
                            param_ty,
                            Type::Ref { mutable: true, .. } | Type::RawPtr { mutable: true, .. }
                        ) {
                            if let Some(name) = root_ident(arg) {
                                mutated.insert(name.to_string());
                            }
                        }
                    }
                }
            }
            for a in args {
                collect_mutations_in_expr(a, syms, mutated);
            }
        }
        Expr::FieldAccess { object, .. } | Expr::ArrowAccess { object, .. } => {
            collect_mutations_in_expr(object, syms, mutated)
        }
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_mutations_in_expr(cond, syms, mutated);
            collect_mutations_in_expr(then_expr, syms, mutated);
            collect_mutations_in_expr(else_expr, syms, mutated);
        }
        _ => {}
    }
}

fn apply_mutations_in_stmts(stmts: &mut [Stmt], mutated: &HashSet<String>) {
    for stmt in stmts.iter_mut() {
        match stmt {
            Stmt::VarDecl { name, mutable, .. } => {
                if mutated.contains(name) {
                    *mutable = true;
                }
            }
            Stmt::If {
                then_branch,
                else_branch,
                ..
            }
            | Stmt::IfLetSome {
                then_branch,
                else_branch,
                ..
            } => {
                apply_mutations_in_stmts(then_branch, mutated);
                if let Some(eb) = else_branch {
                    apply_mutations_in_stmts(eb, mutated);
                }
            }
            Stmt::While { body, .. }
            | Stmt::WhileLetSome { body, .. }
            | Stmt::Loop { body }
            | Stmt::ForRange { body, .. }
            | Stmt::ForEach { body, .. } => apply_mutations_in_stmts(body, mutated),
            Stmt::ForCStyle {
                init,
                step,
                body,
                ..
            } => {
                if let Some(i) = init {
                    apply_mutations_in_stmts(std::slice::from_mut(i.as_mut()), mutated);
                }
                if let Some(s) = step {
                    apply_mutations_in_stmts(std::slice::from_mut(s.as_mut()), mutated);
                }
                apply_mutations_in_stmts(body, mutated);
            }
            Stmt::Match { arms, .. } => {
                for arm in arms {
                    apply_mutations_in_stmts(&mut arm.body, mutated);
                }
            }
            Stmt::TryCatch {
                try_body,
                catch_body,
                extra_catches,
                ..
            } => {
                apply_mutations_in_stmts(try_body, mutated);
                apply_mutations_in_stmts(catch_body, mutated);
                for cc in extra_catches {
                    apply_mutations_in_stmts(&mut cc.body, mutated);
                }
            }
            Stmt::TryResultMatch {
                try_body,
                catches,
                ..
            } => {
                apply_mutations_in_stmts(try_body, mutated);
                for cc in catches {
                    apply_mutations_in_stmts(&mut cc.body, mutated);
                }
            }
            Stmt::IfLetDowncast { body, .. }
            | Stmt::Block(body)
            | Stmt::DoWhile { body, .. }
            | Stmt::ForEachKV { body, .. }
            | Stmt::ForEnumerate { body, .. }
            | Stmt::ForRangeRev { body, .. } => {
                apply_mutations_in_stmts(body, mutated);
            }
            Stmt::IfLet {
                then_branch,
                else_branch,
                ..
            } => {
                apply_mutations_in_stmts(then_branch, mutated);
                if let Some(eb) = else_branch {
                    apply_mutations_in_stmts(eb, mutated);
                }
            }
            Stmt::DuffSwitch { cases, .. } => {
                for (_, stmts) in cases {
                    apply_mutations_in_stmts(stmts, mutated);
                }
            }
            _ => {}
        }
    }
}
