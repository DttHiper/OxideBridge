use crate::ir::*;
use std::collections::BTreeMap;

/// Applies custom `[type_mappings]` from `oxidebridge.toml` across all types in `program`.
pub fn apply_type_mappings(program: &mut Program, mappings: &BTreeMap<String, String>) {
    if mappings.is_empty() {
        return;
    }
    for item in &mut program.items {
        match item {
            Item::Struct(s) => {
                for f in &mut s.fields {
                    rewrite_type(&mut f.ty, mappings);
                }
                for sf in &mut s.static_fields {
                    rewrite_type(&mut sf.ty, mappings);
                    rewrite_expr_types(&mut sf.init, mappings);
                }
                if let Some(ref mut dt) = s.destructor {
                    rewrite_stmts(dt, mappings);
                }
            }
            Item::Enum(e) => {
                for v in &mut e.variants {
                    match &mut v.fields {
                        EnumVariantKind::Unit => {}
                        EnumVariantKind::Tuple(tys) => {
                            for t in tys {
                                rewrite_type(t, mappings);
                            }
                        }
                        EnumVariantKind::Struct(fields) => {
                            for f in fields {
                                rewrite_type(&mut f.ty, mappings);
                            }
                        }
                    }
                }
            }
            Item::Impl(imp) => {
                for m in &mut imp.methods {
                    rewrite_fn(m, mappings);
                }
            }
            Item::Function(f) => rewrite_fn(f, mappings),
            Item::Const(c) => {
                rewrite_type(&mut c.ty, mappings);
                rewrite_expr_types(&mut c.value, mappings);
            }
            Item::TypeAlias { ty, .. } => rewrite_type(ty, mappings),
            Item::GlobalVar { ty, init, .. } => {
                rewrite_type(ty, mappings);
                rewrite_expr_types(init, mappings);
            }
        }
    }
}

fn rewrite_fn(f: &mut FunctionDef, mappings: &BTreeMap<String, String>) {
    rewrite_type(&mut f.return_type, mappings);
    for p in &mut f.params {
        rewrite_type(&mut p.ty, mappings);
        if let Some(ref mut d) = p.default_val {
            rewrite_expr_types(d, mappings);
        }
    }
    rewrite_stmts(&mut f.body, mappings);
}

fn rewrite_stmts(stmts: &mut [Stmt], mappings: &BTreeMap<String, String>) {
    for stmt in stmts {
        match stmt {
            Stmt::VarDecl { ty, init, .. } => {
                rewrite_type(ty, mappings);
                if let Some(ref mut e) = init {
                    rewrite_expr_types(e, mappings);
                }
            }
            Stmt::Assign { target, value, .. } => {
                rewrite_expr_types(target, mappings);
                rewrite_expr_types(value, mappings);
            }
            Stmt::ExprStmt(e) | Stmt::TailExpr(e) | Stmt::CoYield(e) | Stmt::Delete(e) | Stmt::DropInPlace(e) | Stmt::Throw(e) => {
                rewrite_expr_types(e, mappings);
            }
            Stmt::Return(Some(e)) => rewrite_expr_types(e, mappings),
            Stmt::If { cond, then_branch, else_branch } => {
                rewrite_expr_types(cond, mappings);
                rewrite_stmts(then_branch, mappings);
                if let Some(eb) = else_branch {
                    rewrite_stmts(eb, mappings);
                }
            }
            Stmt::IfLetSome { expr, then_branch, else_branch, .. }
            | Stmt::IfLet { expr, then_branch, else_branch, .. } => {
                rewrite_expr_types(expr, mappings);
                rewrite_stmts(then_branch, mappings);
                if let Some(eb) = else_branch {
                    rewrite_stmts(eb, mappings);
                }
            }
            Stmt::While { cond, body } | Stmt::DoWhile { body, cond } => {
                rewrite_expr_types(cond, mappings);
                rewrite_stmts(body, mappings);
            }
            Stmt::WhileLetSome { expr, body, .. } => {
                rewrite_expr_types(expr, mappings);
                rewrite_stmts(body, mappings);
            }
            Stmt::Loop { body } | Stmt::Block(body) => rewrite_stmts(body, mappings),
            Stmt::ForRange { start, end, step, body, .. } => {
                rewrite_expr_types(start, mappings);
                rewrite_expr_types(end, mappings);
                if let Some(s) = step {
                    rewrite_expr_types(s, mappings);
                }
                rewrite_stmts(body, mappings);
            }
            Stmt::ForRangeRev { start, end, body, .. } => {
                rewrite_expr_types(start, mappings);
                rewrite_expr_types(end, mappings);
                rewrite_stmts(body, mappings);
            }
            Stmt::ForEach { iterable, body, .. }
            | Stmt::ForEachKV { iterable, body, .. }
            | Stmt::ForEnumerate { iterable, body, .. } => {
                rewrite_expr_types(iterable, mappings);
                rewrite_stmts(body, mappings);
            }
            Stmt::ForCStyle { init, cond, step, body } => {
                if let Some(i) = init {
                    rewrite_stmts(std::slice::from_mut(i.as_mut()), mappings);
                }
                if let Some(c) = cond {
                    rewrite_expr_types(c, mappings);
                }
                if let Some(s) = step {
                    rewrite_stmts(std::slice::from_mut(s.as_mut()), mappings);
                }
                rewrite_stmts(body, mappings);
            }
            Stmt::Match { expr, arms } => {
                rewrite_expr_types(expr, mappings);
                for arm in arms {
                    if let Some(ref mut g) = arm.guard {
                        rewrite_expr_types(g, mappings);
                    }
                    rewrite_stmts(&mut arm.body, mappings);
                }
            }
            Stmt::StaticLocal { ty, init, .. } => {
                rewrite_type(ty, mappings);
                rewrite_expr_types(init, mappings);
            }
            Stmt::Assert { cond } => rewrite_expr_types(cond, mappings),
            Stmt::AssertEq { left, right } | Stmt::AssertNe { left, right } => {
                rewrite_expr_types(left, mappings);
                rewrite_expr_types(right, mappings);
            }
            Stmt::Print { args, .. } => {
                for a in args {
                    rewrite_expr_types(a, mappings);
                }
            }
            Stmt::TryCatch { try_body, catch_body, extra_catches, .. } => {
                rewrite_stmts(try_body, mappings);
                rewrite_stmts(catch_body, mappings);
                for cc in extra_catches {
                    rewrite_stmts(&mut cc.body, mappings);
                }
            }
            Stmt::TryResultMatch { try_body, catches, .. } => {
                rewrite_stmts(try_body, mappings);
                for cc in catches {
                    rewrite_stmts(&mut cc.body, mappings);
                }
            }
            Stmt::IfLetDowncast { expr, body, .. } => {
                rewrite_expr_types(expr, mappings);
                rewrite_stmts(body, mappings);
            }
            Stmt::StructuredBind { init, .. } => rewrite_expr_types(init, mappings),
            _ => {}
        }
    }
}

fn rewrite_expr_types(expr: &mut Expr, mappings: &BTreeMap<String, String>) {
    match expr {
        Expr::Cast { expr: inner, ty } => {
            rewrite_expr_types(inner, mappings);
            rewrite_type(ty, mappings);
        }
        Expr::SizeOf(ty) | Expr::VaArg(ty) => rewrite_type(ty, mappings),
        Expr::Binary { left, right, .. } | Expr::Comma(left, right) => {
            rewrite_expr_types(left, mappings);
            rewrite_expr_types(right, mappings);
        }
        Expr::Unary { operand, .. }
        | Expr::AddrOf(operand)
        | Expr::Move(operand)
        | Expr::SomeExpr(operand)
        | Expr::OkExpr(operand)
        | Expr::ErrExpr(operand)
        | Expr::Try(operand)
        | Expr::BoxNew(operand)
        | Expr::DynamicCast { expr: operand, .. } => rewrite_expr_types(operand, mappings),
        Expr::Call { func, args } => {
            rewrite_expr_types(func, mappings);
            for a in args {
                rewrite_expr_types(a, mappings);
            }
        }
        Expr::MethodCall { receiver, args, .. } | Expr::ArrowCall { receiver, args, .. } => {
            rewrite_expr_types(receiver, mappings);
            for a in args {
                rewrite_expr_types(a, mappings);
            }
        }
        Expr::StaticCall { args, .. } | Expr::EnumVariant { args, .. } => {
            for a in args {
                rewrite_expr_types(a, mappings);
            }
        }
        Expr::Lambda { params, return_type, body, .. } => {
            rewrite_type(return_type, mappings);
            for p in params {
                rewrite_type(&mut p.ty, mappings);
            }
            rewrite_stmts(body, mappings);
        }
        _ => {}
    }
}

fn type_lookup_keys(ty: &Type) -> &'static [&'static str] {
    match ty {
        Type::Void => &["void", "()"],
        Type::Bool => &["bool"],
        Type::Char => &["char"],
        Type::I8 => &["i8", "int8_t", "std::int8_t"],
        Type::I16 => &["i16", "int16_t", "std::int16_t", "short"],
        Type::I32 => &["i32", "int", "int32_t", "std::int32_t"],
        Type::I64 => &["i64", "long", "long long", "int64_t", "std::int64_t"],
        Type::ISize => &["isize", "ptrdiff_t", "std::ptrdiff_t", "ssize_t"],
        Type::U8 => &["u8", "uint8_t", "std::uint8_t", "unsigned char"],
        Type::U16 => &["u16", "uint16_t", "std::uint16_t", "unsigned short"],
        Type::U32 => &["u32", "uint32_t", "std::uint32_t", "unsigned int"],
        Type::U64 => &["u64", "uint64_t", "std::uint64_t", "unsigned long long"],
        Type::USize => &["usize", "size_t", "std::size_t"],
        Type::F32 => &["f32", "float"],
        Type::F64 => &["f64", "double"],
        Type::String => &["String", "std::string", "string"],
        _ => &[],
    }
}

fn rewrite_type(ty: &mut Type, mappings: &BTreeMap<String, String>) {
    if let Type::Named(name) = ty {
        if let Some(mapped) = mappings.get(name.as_str()) {
            *ty = parse_mapped_type(mapped);
            return;
        }
    }
    for key in type_lookup_keys(ty) {
        if let Some(mapped) = mappings.get(*key) {
            *ty = parse_mapped_type(mapped);
            return;
        }
    }
    match ty {
        Type::Vec(inner)
        | Type::Option(inner)
        | Type::UniquePtr(inner)
        | Type::SharedPtr(inner)
        | Type::BTreeSet(inner)
        | Type::HashSet(inner)
        | Type::Deque(inner)
        | Type::Stack(inner)
        | Type::PriorityQueue(inner)
        | Type::Queue(inner)
        | Type::Array(inner, _)
        | Type::MaybeUninit(inner)
        | Type::RValRef(inner)
        | Type::Atomic(inner)
        | Type::Arc(inner)
        | Type::MutexOf(inner) => rewrite_type(inner, mappings),
        Type::Ref { inner, .. } | Type::RawPtr { inner, .. } => rewrite_type(inner, mappings),
        Type::HashMap(k, v) | Type::BTreeMap(k, v) | Type::Result(k, v) => {
            rewrite_type(k, mappings);
            rewrite_type(v, mappings);
        }
        Type::Tuple(tys) | Type::GenericNamed(_, tys) | Type::Variant(tys) => {
            for t in tys {
                rewrite_type(t, mappings);
            }
        }
        Type::FnPtr { params, ret } | Type::FnType { params, ret } => {
            for p in params {
                rewrite_type(p, mappings);
            }
            rewrite_type(ret, mappings);
        }
        _ => {}
    }
}

pub fn parse_mapped_type(raw: &str) -> Type {
    let s = raw.trim();
    match s {
        "void" | "()" => Type::Void,
        "bool" => Type::Bool,
        "char" => Type::Char,
        "i8" | "int8_t" | "std::int8_t" => Type::I8,
        "i16" | "int16_t" | "std::int16_t" | "short" => Type::I16,
        "i32" | "int" | "int32_t" | "std::int32_t" => Type::I32,
        "i64" | "long" | "long long" | "int64_t" | "std::int64_t" => Type::I64,
        "isize" | "ptrdiff_t" | "std::ptrdiff_t" => Type::ISize,
        "u8" | "uint8_t" | "std::uint8_t" | "unsigned char" => Type::U8,
        "u16" | "uint16_t" | "std::uint16_t" | "unsigned short" => Type::U16,
        "u32" | "uint32_t" | "std::uint32_t" | "unsigned int" => Type::U32,
        "u64" | "uint64_t" | "std::uint64_t" | "unsigned long long" => Type::U64,
        "usize" | "size_t" | "std::size_t" => Type::USize,
        "f32" | "float" => Type::F32,
        "f64" | "double" => Type::F64,
        "String" | "std::string" => Type::String,
        _ => {
            if let Some(inner) = s.strip_prefix("Vec<").and_then(|x| x.strip_suffix('>')) {
                Type::Vec(Box::new(parse_mapped_type(inner)))
            } else if let Some(inner) = s.strip_prefix("std::vector<").and_then(|x| x.strip_suffix('>')) {
                Type::Vec(Box::new(parse_mapped_type(inner)))
            } else if let Some(inner) = s.strip_prefix("Option<").and_then(|x| x.strip_suffix('>')) {
                Type::Option(Box::new(parse_mapped_type(inner)))
            } else if let Some(inner) = s.strip_prefix("std::optional<").and_then(|x| x.strip_suffix('>')) {
                Type::Option(Box::new(parse_mapped_type(inner)))
            } else {
                Type::Named(s.to_string())
            }
        }
    }
}
