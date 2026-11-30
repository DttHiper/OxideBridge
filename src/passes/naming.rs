use crate::diagnostics::Language;
use crate::ir::*;
use std::collections::{HashMap, HashSet};

/// Converts an identifier to `snake_case`.
pub fn to_snake_case(s: &str) -> String {
    if s.is_empty() || s.starts_with('~') || s.starts_with("__") {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
            continue;
        }
        if c.is_ascii_uppercase() {
            let prev_lower_or_digit = i > 0 && (chars[i - 1].is_ascii_lowercase() || chars[i - 1].is_ascii_digit());
            let next_lower = i + 1 < chars.len() && chars[i + 1].is_ascii_lowercase();
            let prev_upper = i > 0 && chars[i - 1].is_ascii_uppercase();
            if i > 0 && (prev_lower_or_digit || (prev_upper && next_lower)) && !out.ends_with('_') {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c.to_ascii_lowercase());
        }
    }
    while out.ends_with('_') && !s.ends_with('_') {
        out.pop();
    }
    if out.is_empty() { s.to_string() } else { out }
}

/// Converts an identifier to `UpperCamelCase` (PascalCase).
pub fn to_upper_camel_case(s: &str) -> String {
    if s.is_empty() || s.starts_with('~') || s.starts_with("__") {
        return s.to_string();
    }
    let snake = if s.contains('_') {
        s.to_string()
    } else {
        to_snake_case(s)
    };
    let mut out = String::with_capacity(s.len());
    for part in snake.split('_').filter(|p| !p.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            for c in chars {
                out.push(c.to_ascii_lowercase());
            }
        }
    }
    if out.is_empty() { s.to_string() } else { out }
}

/// Converts an identifier to `camelCase`.
pub fn to_camel_case(s: &str) -> String {
    if s.is_empty() || s.starts_with('~') || s.starts_with("__") {
        return s.to_string();
    }
    let pascal = to_upper_camel_case(s);
    let mut chars = pascal.chars();
    let Some(first) = chars.next() else {
        return s.to_string();
    };
    let mut out = String::with_capacity(pascal.len());
    out.push(first.to_ascii_lowercase());
    out.extend(chars);
    out
}

/// Converts an identifier to `SCREAMING_SNAKE_CASE`.
pub fn to_screaming_snake_case(s: &str) -> String {
    if s.is_empty() || s.starts_with("__") {
        return s.to_string();
    }
    to_snake_case(s).to_ascii_uppercase()
}

fn is_protected_ident(name: &str) -> bool {
    matches!(
        name,
        "main"
            | "new"
            | "default"
            | "drop"
            | "clone"
            | "fmt"
            | "from"
            | "into"
            | "iter"
            | "into_iter"
            | "next"
            | "len"
            | "push"
            | "pop"
            | "push_back"
            | "pop_back"
            | "push_front"
            | "pop_front"
            | "empty"
            | "is_empty"
            | "size"
            | "clear"
            | "contains"
            | "insert"
            | "remove"
            | "get"
            | "find"
            | "begin"
            | "end"
            | "front"
            | "back"
            | "top"
            | "join"
            | "lock"
            | "unlock"
            | "wait"
            | "notify_one"
            | "notify_all"
            | "load"
            | "store"
            | "fetch_add"
            | "fetch_sub"
            | "swap"
            | "unwrap"
            | "expect"
            | "to_string"
            | "as_str"
            | "self"
            | "Self"
            | "this"
            | "Some"
            | "None"
            | "Ok"
            | "Err"
            | "std"
            | "Ordering"
            | "SeqCst"
            | "Relaxed"
            | "Acquire"
            | "Release"
            | "AcqRel"
    ) || name.starts_with('~')
        || name.starts_with("__")
}

#[derive(Debug, Clone, Default)]
pub struct RenamePlan {
    pub types: HashMap<String, String>,
    pub variants: HashMap<String, String>,
    pub funcs: HashMap<String, String>,
    pub methods: HashMap<String, String>,
    pub fields: HashMap<String, String>,
    pub consts: HashMap<String, String>,
    pub target_is_rust: bool,
}

impl RenamePlan {
    pub fn from_programs(programs: &[&Program], target: Language) -> Self {
        let mut plan = Self {
            target_is_rust: target == Language::Rust,
            ..Self::default()
        };
        let mut type_names = HashSet::new();

        for prog in programs {
            for item in &prog.items {
                match item {
                    Item::Struct(s) => {
                        type_names.insert(s.name.clone());
                    }
                    Item::Enum(e) => {
                        type_names.insert(e.name.clone());
                    }
                    Item::TypeAlias { name, .. } => {
                        type_names.insert(name.clone());
                    }
                    _ => {}
                }
            }
        }

        for prog in programs {
            for item in &prog.items {
                match item {
                    Item::Struct(s) => {
                        let new_ty = convert_type_name(&s.name);
                        if new_ty != s.name && !is_protected_ident(&s.name) {
                            plan.types.insert(s.name.clone(), new_ty);
                        }
                        for f in &s.fields {
                            let nf = convert_value_name(&f.name, target);
                            if nf != f.name && !is_protected_ident(&f.name) {
                                plan.fields.insert(f.name.clone(), nf);
                            }
                        }
                        for sf in &s.static_fields {
                            let nsf = convert_const_name(&sf.name);
                            if nsf != sf.name && !is_protected_ident(&sf.name) {
                                plan.consts.insert(sf.name.clone(), nsf);
                            }
                        }
                    }
                    Item::Enum(e) => {
                        let new_ty = convert_type_name(&e.name);
                        if new_ty != e.name && !is_protected_ident(&e.name) {
                            plan.types.insert(e.name.clone(), new_ty);
                        }
                        for v in &e.variants {
                            let nv = convert_type_name(&v.name);
                            if nv != v.name && !is_protected_ident(&v.name) {
                                plan.variants.insert(v.name.clone(), nv);
                            }
                            if let EnumVariantKind::Struct(fields) = &v.fields {
                                for f in fields {
                                    let nf = convert_value_name(&f.name, target);
                                    if nf != f.name && !is_protected_ident(&f.name) {
                                        plan.fields.insert(f.name.clone(), nf);
                                    }
                                }
                            }
                        }
                    }
                    Item::TypeAlias { name, .. } => {
                        let new_ty = convert_type_name(name);
                        if new_ty != *name && !is_protected_ident(name) {
                            plan.types.insert(name.clone(), new_ty);
                        }
                    }
                    Item::Const(c) => {
                        let nc = convert_const_name(&c.name);
                        if nc != c.name && !is_protected_ident(&c.name) {
                            plan.consts.insert(c.name.clone(), nc);
                        }
                    }
                    Item::GlobalVar { name, .. } => {
                        let ng = convert_const_name(name);
                        if ng != *name && !is_protected_ident(name) {
                            plan.consts.insert(name.clone(), ng);
                        }
                    }
                    Item::Function(f) => {
                        if !f.is_constructor
                            && !f.is_extern
                            && f.operator_op.is_none()
                            && f.conv_target.is_none()
                            && !is_protected_ident(&f.name)
                            && !type_names.contains(&f.name)
                        {
                            let nf = convert_value_name(&f.name, target);
                            if nf != f.name {
                                plan.funcs.insert(f.name.clone(), nf);
                            }
                        }
                    }
                    Item::Impl(imp) => {
                        for m in &imp.methods {
                            if !m.is_constructor
                                && m.operator_op.is_none()
                                && m.conv_target.is_none()
                                && !is_protected_ident(&m.name)
                                && !type_names.contains(&m.name)
                            {
                                let nm = convert_value_name(&m.name, target);
                                if nm != m.name {
                                    plan.methods.insert(m.name.clone(), nm);
                                }
                            }
                        }
                    }
                }
            }
        }
        plan
    }

    pub fn apply(&self, program: &mut Program) {
        let target = if self.target_is_rust {
            Language::Rust
        } else {
            Language::Cpp
        };
        for item in &mut program.items {
            match item {
                Item::Struct(s) => {
                    if let Some(nt) = self.types.get(&s.name) {
                        s.name = nt.clone();
                    }
                    if let Some(ref mut pr) = s.poly_root {
                        if let Some(nt) = self.types.get(pr.as_str()) {
                            *pr = nt.clone();
                        }
                    }
                    for b in &mut s.bases {
                        if let Some(nt) = self.types.get(&b.name) {
                            b.name = nt.clone();
                        }
                        for ta in &mut b.template_args {
                            self.rewrite_type(ta);
                        }
                    }
                    for f in &mut s.fields {
                        if let Some(nf) = self.fields.get(&f.name) {
                            f.name = nf.clone();
                        }
                        self.rewrite_type(&mut f.ty);
                        if let Some(ref mut d) = f.default_init {
                            self.rewrite_expr(d, &HashMap::new());
                        }
                    }
                    for sf in &mut s.static_fields {
                        if let Some(nc) = self.consts.get(&sf.name) {
                            sf.name = nc.clone();
                        }
                        self.rewrite_type(&mut sf.ty);
                        self.rewrite_expr(&mut sf.init, &HashMap::new());
                    }
                    if let Some(ref mut dt) = s.destructor {
                        let mut locals = HashMap::new();
                        self.rewrite_stmts(dt, &mut locals, target);
                    }
                }
                Item::Enum(e) => {
                    if let Some(nt) = self.types.get(&e.name) {
                        e.name = nt.clone();
                    }
                    for v in &mut e.variants {
                        if let Some(nv) = self.variants.get(&v.name) {
                            v.name = nv.clone();
                        }
                        match &mut v.fields {
                            EnumVariantKind::Unit => {}
                            EnumVariantKind::Tuple(tys) => {
                                for t in tys {
                                    self.rewrite_type(t);
                                }
                            }
                            EnumVariantKind::Struct(fields) => {
                                for f in fields {
                                    if let Some(nf) = self.fields.get(&f.name) {
                                        f.name = nf.clone();
                                    }
                                    self.rewrite_type(&mut f.ty);
                                }
                            }
                        }
                    }
                }
                Item::TypeAlias { name, ty } => {
                    if let Some(nt) = self.types.get(name.as_str()) {
                        *name = nt.clone();
                    }
                    self.rewrite_type(ty);
                }
                Item::Const(c) => {
                    if let Some(nc) = self.consts.get(&c.name) {
                        c.name = nc.clone();
                    }
                    self.rewrite_type(&mut c.ty);
                    self.rewrite_expr(&mut c.value, &HashMap::new());
                }
                Item::GlobalVar { name, ty, init, .. } => {
                    if let Some(nc) = self.consts.get(name.as_str()) {
                        *name = nc.clone();
                    }
                    self.rewrite_type(ty);
                    self.rewrite_expr(init, &HashMap::new());
                }
                Item::Function(f) => {
                    if !f.is_constructor && !f.is_extern && f.operator_op.is_none() {
                        if let Some(nf) = self.funcs.get(&f.name) {
                            f.name = nf.clone();
                        }
                    }
                    self.rewrite_fn(f, target);
                }
                Item::Impl(imp) => {
                    if let Some(nt) = self.types.get(&imp.target) {
                        imp.target = nt.clone();
                    }
                    for m in &mut imp.methods {
                        if !m.is_constructor && m.operator_op.is_none() {
                            if let Some(nm) = self.methods.get(&m.name) {
                                m.name = nm.clone();
                            }
                        }
                        self.rewrite_fn(m, target);
                    }
                }
            }
        }
    }

    fn rewrite_fn(&self, f: &mut FunctionDef, target: Language) {
        self.rewrite_type(&mut f.return_type);
        let mut locals = HashMap::new();
        for p in &mut f.params {
            self.rewrite_type(&mut p.ty);
            if !is_protected_ident(&p.name) {
                let np = convert_value_name(&p.name, target);
                if np != p.name {
                    locals.insert(p.name.clone(), np.clone());
                    p.name = np;
                }
            }
            if let Some(ref mut d) = p.default_val {
                self.rewrite_expr(d, &locals);
            }
        }
        self.rewrite_stmts(&mut f.body, &mut locals, target);
    }

    fn bind_local(&self, name: &mut String, locals: &mut HashMap<String, String>, target: Language) {
        if !is_protected_ident(name) {
            let nl = convert_value_name(name, target);
            if nl != *name {
                locals.insert(name.clone(), nl.clone());
                *name = nl;
            }
        }
    }

    fn rewrite_stmts(&self, stmts: &mut [Stmt], locals: &mut HashMap<String, String>, target: Language) {
        for stmt in stmts {
            match stmt {
                Stmt::VarDecl { name, ty, init, .. } => {
                    self.rewrite_type(ty);
                    if let Some(ref mut e) = init {
                        self.rewrite_expr(e, locals);
                    }
                    self.bind_local(name, locals, target);
                }
                Stmt::Assign { target: tgt, value, .. } => {
                    self.rewrite_expr(tgt, locals);
                    self.rewrite_expr(value, locals);
                }
                Stmt::ExprStmt(e)
                | Stmt::TailExpr(e)
                | Stmt::Delete(e)
                | Stmt::DropInPlace(e)
                | Stmt::Throw(e)
                | Stmt::CoYield(e) => self.rewrite_expr(e, locals),
                Stmt::Return(Some(e)) => self.rewrite_expr(e, locals),
                Stmt::If { cond, then_branch, else_branch } => {
                    self.rewrite_expr(cond, locals);
                    self.rewrite_stmts(then_branch, locals, target);
                    if let Some(eb) = else_branch {
                        self.rewrite_stmts(eb, locals, target);
                    }
                }
                Stmt::IfLetSome { binding, expr, then_branch, else_branch } => {
                    self.rewrite_expr(expr, locals);
                    self.bind_local(binding, locals, target);
                    self.rewrite_stmts(then_branch, locals, target);
                    if let Some(eb) = else_branch {
                        self.rewrite_stmts(eb, locals, target);
                    }
                }
                Stmt::IfLet { pattern, expr, then_branch, else_branch } => {
                    self.rewrite_expr(expr, locals);
                    self.rewrite_pattern(pattern, locals, target);
                    self.rewrite_stmts(then_branch, locals, target);
                    if let Some(eb) = else_branch {
                        self.rewrite_stmts(eb, locals, target);
                    }
                }
                Stmt::While { cond, body } | Stmt::DoWhile { body, cond } => {
                    self.rewrite_expr(cond, locals);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::WhileLetSome { binding, expr, body } => {
                    self.rewrite_expr(expr, locals);
                    self.bind_local(binding, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::Loop { body } | Stmt::Block(body) => self.rewrite_stmts(body, locals, target),
                Stmt::ForRange { var, start, end, step, body, .. } => {
                    self.rewrite_expr(start, locals);
                    self.rewrite_expr(end, locals);
                    if let Some(s) = step {
                        self.rewrite_expr(s, locals);
                    }
                    self.bind_local(var, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::ForRangeRev { var, start, end, body, .. } => {
                    self.rewrite_expr(start, locals);
                    self.rewrite_expr(end, locals);
                    self.bind_local(var, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::ForEach { var, iterable, body, .. } => {
                    self.rewrite_expr(iterable, locals);
                    self.bind_local(var, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::ForEachKV { k_var, v_var, iterable, body } => {
                    self.rewrite_expr(iterable, locals);
                    self.bind_local(k_var, locals, target);
                    self.bind_local(v_var, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::ForEnumerate { idx_var, val_var, iterable, body } => {
                    self.rewrite_expr(iterable, locals);
                    self.bind_local(idx_var, locals, target);
                    self.bind_local(val_var, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::ForCStyle { init, cond, step, body } => {
                    if let Some(i) = init {
                        self.rewrite_stmts(std::slice::from_mut(i.as_mut()), locals, target);
                    }
                    if let Some(c) = cond {
                        self.rewrite_expr(c, locals);
                    }
                    if let Some(s) = step {
                        self.rewrite_stmts(std::slice::from_mut(s.as_mut()), locals, target);
                    }
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::Match { expr, arms } => {
                    self.rewrite_expr(expr, locals);
                    for arm in arms {
                        self.rewrite_pattern(&mut arm.pattern, locals, target);
                        if let Some(ref mut g) = arm.guard {
                            self.rewrite_expr(g, locals);
                        }
                        self.rewrite_stmts(&mut arm.body, locals, target);
                    }
                }
                Stmt::Print { args, .. } => {
                    for a in args {
                        self.rewrite_expr(a, locals);
                    }
                }
                Stmt::TryCatch { try_body, catch_var, catch_body, extra_catches, .. } => {
                    self.rewrite_stmts(try_body, locals, target);
                    if let Some(ref mut cv) = catch_var {
                        self.bind_local(cv, locals, target);
                    }
                    self.rewrite_stmts(catch_body, locals, target);
                    for cc in extra_catches {
                        if let Some(ref mut cv) = cc.var {
                            self.bind_local(cv, locals, target);
                        }
                        self.rewrite_stmts(&mut cc.body, locals, target);
                    }
                }
                Stmt::TryResultMatch { try_body, catches, .. } => {
                    self.rewrite_stmts(try_body, locals, target);
                    for cc in catches {
                        if let Some(ref mut cv) = cc.var {
                            self.bind_local(cv, locals, target);
                        }
                        self.rewrite_stmts(&mut cc.body, locals, target);
                    }
                }
                Stmt::IfLetDowncast { var, target_type, expr, body } => {
                    if let Some(nt) = self.types.get(target_type.as_str()) {
                        *target_type = nt.clone();
                    }
                    self.rewrite_expr(expr, locals);
                    self.bind_local(var, locals, target);
                    self.rewrite_stmts(body, locals, target);
                }
                Stmt::StructuredBind { vars, init } => {
                    self.rewrite_expr(init, locals);
                    for v in vars {
                        self.bind_local(v, locals, target);
                    }
                }
                Stmt::LockGuard { var, mutex } => {
                    self.bind_local(var, locals, target);
                    if let Some(nm) = locals.get(mutex.as_str()) {
                        *mutex = nm.clone();
                    }
                }
                Stmt::StaticLocal { name, ty, init } => {
                    self.rewrite_type(ty);
                    self.rewrite_expr(init, locals);
                    self.bind_local(name, locals, target);
                }
                Stmt::Assert { cond } => self.rewrite_expr(cond, locals),
                Stmt::AssertEq { left, right } | Stmt::AssertNe { left, right } => {
                    self.rewrite_expr(left, locals);
                    self.rewrite_expr(right, locals);
                }
                _ => {}
            }
        }
    }

    fn rewrite_pattern(&self, pat: &mut Pattern, locals: &mut HashMap<String, String>, target: Language) {
        match pat {
            Pattern::EnumVariant { enum_name, variant, bindings } => {
                if let Some(ref mut en) = enum_name {
                    if let Some(nt) = self.types.get(en.as_str()) {
                        *en = nt.clone();
                    }
                }
                if let Some(nv) = self.variants.get(variant.as_str()) {
                    *variant = nv.clone();
                }
                for b in bindings {
                    self.bind_local(b, locals, target);
                }
            }
            Pattern::StructVariant { enum_name, variant, fields } => {
                if let Some(ref mut en) = enum_name {
                    if let Some(nt) = self.types.get(en.as_str()) {
                        *en = nt.clone();
                    }
                }
                if let Some(nv) = self.variants.get(variant.as_str()) {
                    *variant = nv.clone();
                }
                for (fname, bname) in fields {
                    if let Some(nf) = self.fields.get(fname.as_str()) {
                        *fname = nf.clone();
                    }
                    self.bind_local(bname, locals, target);
                }
            }
            Pattern::Some(b) | Pattern::Ok(b) | Pattern::Err(b) | Pattern::Binding(b) => {
                self.bind_local(b, locals, target);
            }
            Pattern::Or(pats) => {
                for p in pats {
                    self.rewrite_pattern(p, locals, target);
                }
            }
            _ => {}
        }
    }

    fn rewrite_expr(&self, expr: &mut Expr, locals: &HashMap<String, String>) {
        let target = if self.target_is_rust {
            Language::Rust
        } else {
            Language::Cpp
        };
        match expr {
            Expr::Ident(n) => {
                if let Some(nl) = locals.get(n.as_str()) {
                    *n = nl.clone();
                } else if let Some(nf) = self.funcs.get(n.as_str()) {
                    *n = nf.clone();
                } else if let Some(nc) = self.consts.get(n.as_str()) {
                    *n = nc.clone();
                } else if let Some(nt) = self.types.get(n.as_str()) {
                    *n = nt.clone();
                }
            }
            Expr::Binary { left, right, .. } | Expr::Comma(left, right) => {
                self.rewrite_expr(left, locals);
                self.rewrite_expr(right, locals);
            }
            Expr::Unary { operand, .. }
            | Expr::AddrOf(operand)
            | Expr::Move(operand)
            | Expr::SomeExpr(operand)
            | Expr::OkExpr(operand)
            | Expr::ErrExpr(operand)
            | Expr::Try(operand)
            | Expr::BoxNew(operand)
            | Expr::VariantHolds { variant: operand, .. }
            | Expr::VariantGet { variant: operand, .. } => self.rewrite_expr(operand, locals),
            Expr::TupleGet { tuple, .. } => self.rewrite_expr(tuple, locals),
            Expr::Cast { expr: inner, ty } => {
                self.rewrite_expr(inner, locals);
                self.rewrite_type(ty);
            }
            Expr::SizeOf(ty) | Expr::VaArg(ty) => self.rewrite_type(ty),
            Expr::Call { func, args } => {
                self.rewrite_expr(func, locals);
                for a in args {
                    self.rewrite_expr(a, locals);
                }
            }
            Expr::MethodCall { receiver, method, args } | Expr::ArrowCall { receiver, method, args } => {
                self.rewrite_expr(receiver, locals);
                if let Some(nm) = self.methods.get(method.as_str()) {
                    *method = nm.clone();
                }
                for a in args {
                    self.rewrite_expr(a, locals);
                }
            }
            Expr::StaticCall { ty, method, args } => {
                if let Some(nt) = self.types.get(ty.as_str()) {
                    *ty = nt.clone();
                }
                if let Some(nm) = self.methods.get(method.as_str()) {
                    *method = nm.clone();
                } else if let Some(nv) = self.variants.get(method.as_str()) {
                    *method = nv.clone();
                }
                for a in args {
                    self.rewrite_expr(a, locals);
                }
            }
            Expr::FieldAccess { object, field } | Expr::ArrowAccess { object, field } => {
                self.rewrite_expr(object, locals);
                if let Some(nf) = self.fields.get(field.as_str()) {
                    *field = nf.clone();
                }
            }
            Expr::Index { object, index } => {
                self.rewrite_expr(object, locals);
                self.rewrite_expr(index, locals);
            }
            Expr::StructLit { name, fields } => {
                if let Some(nt) = self.types.get(name.as_str()) {
                    *name = nt.clone();
                }
                for (fname, fval) in fields {
                    if let Some(nf) = self.fields.get(fname.as_str()) {
                        *fname = nf.clone();
                    }
                    self.rewrite_expr(fval, locals);
                }
            }
            Expr::StructVariantLit { enum_name, variant, fields } => {
                if let Some(nt) = self.types.get(enum_name.as_str()) {
                    *enum_name = nt.clone();
                }
                if let Some(nv) = self.variants.get(variant.as_str()) {
                    *variant = nv.clone();
                }
                for (fname, fval) in fields {
                    if let Some(nf) = self.fields.get(fname.as_str()) {
                        *fname = nf.clone();
                    }
                    self.rewrite_expr(fval, locals);
                }
            }
            Expr::EnumVariant { enum_name, variant, args } => {
                if let Some(nt) = self.types.get(enum_name.as_str()) {
                    *enum_name = nt.clone();
                }
                if let Some(nv) = self.variants.get(variant.as_str()) {
                    *variant = nv.clone();
                }
                for a in args {
                    self.rewrite_expr(a, locals);
                }
            }
            Expr::VecLit { elements, repeat } => {
                for e in elements {
                    self.rewrite_expr(e, locals);
                }
                if let Some((a, b)) = repeat {
                    self.rewrite_expr(a, locals);
                    self.rewrite_expr(b, locals);
                }
            }
            Expr::ArrayLit { elements, repeat } => {
                for e in elements {
                    self.rewrite_expr(e, locals);
                }
                if let Some((a, _)) = repeat {
                    self.rewrite_expr(a, locals);
                }
            }
            Expr::TupleLit(els) | Expr::Format { args: els, .. } => {
                for e in els {
                    self.rewrite_expr(e, locals);
                }
            }
            Expr::Ternary { cond, then_expr, else_expr } => {
                self.rewrite_expr(cond, locals);
                self.rewrite_expr(then_expr, locals);
                self.rewrite_expr(else_expr, locals);
            }
            Expr::IncDec { target: tgt, .. } => self.rewrite_expr(tgt, locals),
            Expr::New { ty, args, placement } => {
                if let Some(nt) = self.types.get(ty.as_str()) {
                    *ty = nt.clone();
                }
                for a in args {
                    self.rewrite_expr(a, locals);
                }
                if let Some(p) = placement {
                    self.rewrite_expr(p, locals);
                }
            }
            Expr::DynamicCast { target_type, expr: inner } => {
                if let Some(nt) = self.types.get(target_type.as_str()) {
                    *target_type = nt.clone();
                }
                self.rewrite_expr(inner, locals);
            }
            Expr::StaticFieldRef { ty, field } => {
                if let Some(nt) = self.types.get(ty.as_str()) {
                    *ty = nt.clone();
                }
                if let Some(nc) = self.consts.get(field.as_str()) {
                    *field = nc.clone();
                }
            }
            Expr::Lambda { captures, params, return_type, body, .. } => {
                self.rewrite_type(return_type);
                let mut inner_locals = locals.clone();
                for cap in captures {
                    if let Some(nl) = locals.get(&cap.name) {
                        cap.name = nl.clone();
                    }
                }
                for p in params {
                    self.rewrite_type(&mut p.ty);
                    self.bind_local(&mut p.name, &mut inner_locals, target);
                }
                self.rewrite_stmts(body, &mut inner_locals, target);
            }
            Expr::MemberPtr { class_name, member } => {
                if let Some(nt) = self.types.get(class_name.as_str()) {
                    *class_name = nt.clone();
                }
                if let Some(nm) = self.methods.get(member.as_str()) {
                    *member = nm.clone();
                }
            }
            Expr::ArrowMemberCall { object, member_fn, args } => {
                self.rewrite_expr(object, locals);
                self.rewrite_expr(member_fn, locals);
                for a in args {
                    self.rewrite_expr(a, locals);
                }
            }
            Expr::StreamWrite { stream, items } => {
                self.rewrite_expr(stream, locals);
                for it in items {
                    self.rewrite_expr(it, locals);
                }
            }
            Expr::MatchExpr { expr: inner, arms } => {
                self.rewrite_expr(inner, locals);
                let mut arm_locals = locals.clone();
                for arm in arms {
                    self.rewrite_pattern(&mut arm.pattern, &mut arm_locals, target);
                    if let Some(ref mut g) = arm.guard {
                        self.rewrite_expr(g, &arm_locals);
                    }
                    self.rewrite_stmts(&mut arm.body, &mut arm_locals, target);
                }
            }
            Expr::IfExpr { cond, then_branch, else_branch } => {
                self.rewrite_expr(cond, locals);
                let mut tloc = locals.clone();
                self.rewrite_stmts(then_branch, &mut tloc, target);
                let mut eloc = locals.clone();
                self.rewrite_stmts(else_branch, &mut eloc, target);
            }
            _ => {}
        }
    }

    fn rewrite_type(&self, ty: &mut Type) {
        match ty {
            Type::Named(n) => {
                if let Some(nt) = self.types.get(n.as_str()) {
                    *n = nt.clone();
                }
            }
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
            | Type::MutexOf(inner) => self.rewrite_type(inner),
            Type::Ref { inner, .. } | Type::RawPtr { inner, .. } => self.rewrite_type(inner),
            Type::HashMap(k, v) | Type::BTreeMap(k, v) | Type::Result(k, v) => {
                self.rewrite_type(k);
                self.rewrite_type(v);
            }
            Type::Tuple(tys) | Type::GenericNamed(_, tys) | Type::Variant(tys) => {
                for t in tys {
                    self.rewrite_type(t);
                }
            }
            Type::FnPtr { params, ret } | Type::FnType { params, ret } => {
                for p in params {
                    self.rewrite_type(p);
                }
                self.rewrite_type(ret);
            }
            Type::MemberFnPtr { class_name, params, ret, .. } => {
                if let Some(nt) = self.types.get(class_name.as_str()) {
                    *class_name = nt.clone();
                }
                for p in params {
                    self.rewrite_type(p);
                }
                self.rewrite_type(ret);
            }
            _ => {}
        }
    }
}

fn convert_type_name(name: &str) -> String {
    to_upper_camel_case(name)
}

fn convert_const_name(name: &str) -> String {
    to_screaming_snake_case(name)
}

fn convert_value_name(name: &str, target: Language) -> String {
    match target {
        Language::Rust => to_snake_case(name),
        Language::Cpp => to_camel_case(name),
    }
}
