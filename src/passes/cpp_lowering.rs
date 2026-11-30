use crate::ir::*;
use std::collections::{HashMap, HashSet};

/// Lowers C++-specific OOP, CRTP, virtual/diamond inheritance, static fields,
/// unqualified member accesses, and variadic template overloads into clean IR
/// ready for the Rust backend.
pub fn lower_cpp_for_rust(program: &mut Program) {
    lower_cpp_for_rust_with_structs(program, &HashMap::new());
}

pub fn lower_cpp_for_rust_with_structs(
    program: &mut Program,
    external_structs: &HashMap<String, StructDef>,
) {
    // 1. Collect all struct definitions and impl blocks by name
    let mut struct_map: HashMap<String, StructDef> = HashMap::new();
    let mut impl_map: HashMap<String, Vec<FunctionDef>> = HashMap::new();

    for item in &program.items {
        match item {
            Item::Struct(s) => {
                struct_map.insert(s.name.clone(), s.clone());
            }
            Item::Impl(imp) => {
                impl_map
                    .entry(imp.target.clone())
                    .or_default()
                    .extend(imp.methods.clone());
            }
            _ => {}
        }
    }

    // 2. Identify polymorphic root bases (structs with virtual methods & no polymorphic base)
    let mut poly_roots: HashMap<String, String> = HashMap::new();
    for s in struct_map.values() {
        if s.is_polymorphic && s.bases.is_empty() {
            poly_roots.insert(s.name.clone(), s.name.clone());
        }
    }
    // Propagate poly_root transitively through inheritance
    let mut changed = true;
    while changed {
        changed = false;
        for s in struct_map.values() {
            if poly_roots.contains_key(&s.name) {
                continue;
            }
            for b in &s.bases {
                if let Some(root) = poly_roots.get(&b.name).cloned() {
                    poly_roots.insert(s.name.clone(), root);
                    changed = true;
                    break;
                }
            }
        }
    }

    // 3. Resolve inheritance (both virtual/diamond and CRTP templates) for non-template structs
    // Identify template structs that are used as CRTP/base classes (those get inlined into derived)
    let mut crtp_bases: HashSet<String> = HashSet::new();
    for s in struct_map.values() {
        for b in &s.bases {
            if struct_map
                .get(&b.name)
                .is_some_and(|bs| !bs.template_params.is_empty())
            {
                crtp_bases.insert(b.name.clone());
            }
        }
    }

    let mut lowered_structs: HashMap<String, StructDef> = HashMap::new();
    let mut lowered_impls: HashMap<String, Vec<FunctionDef>> = HashMap::new();

    for (name, orig_s) in &struct_map {
        if crtp_bases.contains(name) {
            continue; // Uninstantiated CRTP base template class (e.g. Counter<Derived>)
        }
        let mut s = orig_s.clone();
        if let Some(root) = poly_roots.get(name) {
            s.is_polymorphic = true;
            s.poly_root = Some(root.clone());
        }

        let raw_methods = impl_map.get(name).cloned().unwrap_or_default();
        let mut methods = Vec::with_capacity(raw_methods.len());
        for m in raw_methods {
            if m.name == "~destructor" {
                s.destructor = Some(m.body);
            } else {
                methods.push(m);
            }
        }

        // Flatten inherited fields & static fields & CRTP methods transitively
        let mut seen_fields: HashSet<String> = s.fields.iter().map(|f| f.name.clone()).collect();
        let mut seen_statics: HashSet<String> =
            s.static_fields.iter().map(|f| f.name.clone()).collect();
        let mut inherited_fields = Vec::new();
        let mut inherited_ctor_stmts = Vec::new();
        let mut inherited_methods = Vec::new();
        let mut visited_bases = HashSet::new();

        collect_bases_recursive(
            &s.bases,
            name,
            &struct_map,
            &impl_map,
            &mut visited_bases,
            &mut seen_fields,
            &mut seen_statics,
            &mut inherited_fields,
            &mut s.static_fields,
            &mut inherited_ctor_stmts,
            &mut inherited_methods,
        );

        // Prepend inherited fields before own fields
        inherited_fields.extend(s.fields);
        s.fields = inherited_fields;

        // Detect self-referential struct with fixed char array + char* pointer (e.g. Buffer)
        let has_char_arr = s.fields.iter().any(|f| {
            matches!(&f.ty, Type::Array(inner, Some(_)) if **inner == Type::Char)
        });
        let has_char_ptr = s.fields.iter().any(|f| {
            matches!(&f.ty, Type::RawPtr { inner, .. } if **inner == Type::Char)
        });
        if has_char_arr && has_char_ptr {
            s.is_self_ref_pinned = true;
            for f in &mut s.fields {
                if let Type::Array(inner, Some(n)) = &f.ty {
                    if **inner == Type::Char {
                        f.ty = Type::BoxedByteArray(*n);
                    }
                } else if let Type::RawPtr { inner, mutable } = &f.ty {
                    if **inner == Type::Char {
                        f.ty = Type::RawPtr {
                            inner: Box::new(Type::U8),
                            mutable: *mutable,
                        };
                    }
                }
            }
            for m in &mut methods {
                if m.is_move_ctor {
                    for p in &mut m.params {
                        if let Type::RValRef(inner) = &p.ty {
                            p.ty = Type::Ref {
                                inner: inner.clone(),
                                mutable: true,
                            };
                        }
                    }
                }
                if m.is_constructor {
                    // Prepend local declarations for pinned array & raw pointer fields
                    let mut prefix = Vec::new();
                    for f in &s.fields {
                        match &f.ty {
                            Type::BoxedByteArray(_) => {
                                prefix.push(Stmt::VarDecl {
                                    name: f.name.clone(),
                                    ty: f.ty.clone(),
                                    mutable: true,
                                    init: None,
                                });
                            }
                            Type::RawPtr { .. } => {
                                prefix.push(Stmt::VarDecl {
                                    name: f.name.clone(),
                                    ty: f.ty.clone(),
                                    mutable: true,
                                    init: Some(Expr::NullPtr),
                                });
                            }
                            _ => {}
                        }
                    }
                    prefix.extend(m.body.clone());
                    m.body = prefix;
                    if let Some(Stmt::Return(Some(Expr::StructLit {
                        fields: ref mut lit_fields,
                        ..
                    }))) = m.body.last_mut()
                    {
                        if lit_fields.is_empty() {
                            for f in &s.fields {
                                lit_fields.push((f.name.clone(), Expr::Ident(f.name.clone())));
                            }
                        } else {
                            let present: HashSet<String> =
                                lit_fields.iter().map(|(n, _)| n.clone()).collect();
                            for f in &s.fields {
                                if !present.contains(&f.name) {
                                    let def_val = if let Some(ref di) = f.default_init {
                                        di.clone()
                                    } else {
                                        match &f.ty {
                                            Type::Vec(_) => Expr::VecLit {
                                                elements: Vec::new(),
                                                repeat: None,
                                            },
                                            Type::Bool => Expr::BoolLit(false),
                                            Type::F32 | Type::F64 => Expr::FloatLit(0.0),
                                            Type::String => Expr::StringLit(String::new()),
                                            _ => Expr::IntLit(0),
                                        }
                                    };
                                    lit_fields.push((f.name.clone(), def_val));
                                }
                            }
                        }
                    }
                }
            }
        }

        // Add inherited CRTP / polymorphic non-overridden methods
        let own_method_names: HashSet<String> = methods.iter().map(|m| m.name.clone()).collect();
        for mut m in inherited_methods {
            if !own_method_names.contains(&m.name) {
                if s.is_polymorphic {
                    m.is_override = true;
                }
                methods.push(m);
            }
        }

        // Synthesize or enrich constructor
        let has_ctor = methods.iter().any(|m| m.is_constructor);
        let has_default_inits = s.fields.iter().any(|f| f.default_init.is_some());
        if !has_ctor && (!inherited_ctor_stmts.is_empty() || s.fields.is_empty() || has_default_inits) {
            let mut body = inherited_ctor_stmts;
            let lit_fields: Vec<(String, Expr)> = s
                .fields
                .iter()
                .filter_map(|f| f.default_init.as_ref().map(|e| (f.name.clone(), e.clone())))
                .collect();
            body.push(Stmt::Return(Some(Expr::StructLit {
                name: name.clone(),
                fields: lit_fields,
            })));
            methods.insert(
                0,
                FunctionDef {
                    name: "new".to_string(),
                    receiver: Receiver::None,
                    params: Vec::new(),
                    return_type: Type::Named(name.clone()),
                    body,
                    is_pub: true,
                    is_const_method: false,
                    is_constructor: true,
                    is_move_ctor: false,
                    is_virtual: false,
                    is_override: false,
                    template_params: Vec::new(),
                    lifetime_params: Vec::new(),
                    is_variadic: false,
                    is_c_variadic: false,
                    is_coroutine: false,
                    operator_op: None,
                    conv_target: None,
                    is_static: false,
                    is_inline: false,
                    is_extern: false,
                    is_test: false,
                    test_suite: None,
                },
            );
        } else {
            // Resolve `__base__Base_0` constructor initializers into actual inherited fields
            for m in &mut methods {
                if m.is_constructor {
                    if !inherited_ctor_stmts.is_empty() {
                        let mut new_body = inherited_ctor_stmts.clone();
                        new_body.extend(m.body.clone());
                        m.body = new_body;
                    }
                    resolve_ctor_base_inits(&mut m.body, &s.fields);
                    if let Some(Stmt::Return(Some(Expr::StructLit {
                        fields: ref mut lit_fields,
                        ..
                    }))) = m.body.last_mut()
                    {
                        let present: HashSet<String> =
                            lit_fields.iter().map(|(n, _)| n.clone()).collect();
                        for f in &s.fields {
                            if !present.contains(&f.name) {
                                let def_val = if let Some(ref di) = f.default_init {
                                    di.clone()
                                } else {
                                    match &f.ty {
                                        Type::Vec(_) => Expr::VecLit {
                                            elements: Vec::new(),
                                            repeat: None,
                                        },
                                        Type::Bool => Expr::BoolLit(false),
                                        Type::F32 | Type::F64 => Expr::FloatLit(0.0),
                                        Type::String => Expr::StringLit(String::new()),
                                        _ => Expr::IntLit(0),
                                    }
                                };
                                lit_fields.push((f.name.clone(), def_val));
                            }
                        }
                    }
                }
            }
        }

        // Rewrite unqualified field & static field accesses inside methods and destructor
        let field_names: HashSet<String> = s.fields.iter().map(|f| f.name.clone()).collect();
        let static_names: HashSet<String> =
            s.static_fields.iter().map(|f| f.name.clone()).collect();

        for m in &mut methods {
            let param_names: HashSet<String> = m.params.iter().map(|p| p.name.clone()).collect();
            if !m.is_constructor {
                rewrite_member_access_stmts(
                    &mut m.body,
                    name,
                    &field_names,
                    &static_names,
                    &param_names,
                    true,
                );
            } else {
                // Inside constructor body (before final return StructLit), rewrite static field refs
                // and member field refs if not shadowed by params
                let len = m.body.len();
                if len > 0 {
                    rewrite_member_access_stmts(
                        &mut m.body[..len - 1],
                        name,
                        &field_names,
                        &static_names,
                        &param_names,
                        false,
                    );
                }
                // In constructor body statements (like `std::cout << "Acildi: " << id`),
                // if `id` is a field initialized in the final StructLit, replace with its init expr or local!
                let init_map = extract_ctor_init_map(&m.body);
                if len > 1 {
                    substitute_ctor_field_reads(&mut m.body[..len - 1], &init_map, &param_names);
                }
            }
        }

        if let Some(ref mut dtor) = s.destructor {
            let empty_params = HashSet::new();
            rewrite_member_access_stmts(dtor, name, &field_names, &static_names, &empty_params, true);
        }

        lowered_structs.insert(name.clone(), s);
        if !methods.is_empty() {
            lowered_impls.insert(name.clone(), methods);
        }
    }

    // 3b. Lower out-of-line impl blocks whose struct definition lives in another module
    for (target, mut methods) in impl_map {
        if struct_map.contains_key(&target) {
            continue;
        }
        if let Some(ext_s) = external_structs.get(&target) {
            for m in &mut methods {
                if m.is_constructor {
                    if let Some(Stmt::Return(Some(Expr::StructLit {
                        fields: ref mut lit_fields,
                        ..
                    }))) = m.body.last_mut()
                    {
                        let present: HashSet<String> =
                            lit_fields.iter().map(|(n, _)| n.clone()).collect();
                        for f in &ext_s.fields {
                            if !present.contains(&f.name) {
                                let def_val = if let Some(ref di) = f.default_init {
                                    di.clone()
                                } else {
                                    match &f.ty {
                                        Type::Vec(_) => Expr::VecLit {
                                            elements: Vec::new(),
                                            repeat: None,
                                        },
                                        Type::Bool => Expr::BoolLit(false),
                                        Type::F32 | Type::F64 => Expr::FloatLit(0.0),
                                        Type::String => Expr::StringLit(String::new()),
                                        _ => Expr::IntLit(0),
                                    }
                                };
                                lit_fields.push((f.name.clone(), def_val));
                            }
                        }
                    }
                }
            }
            let field_names: HashSet<String> =
                ext_s.fields.iter().map(|f| f.name.clone()).collect();
            let static_names: HashSet<String> = ext_s
                .static_fields
                .iter()
                .map(|f| f.name.clone())
                .collect();
            for m in &mut methods {
                let param_names: HashSet<String> =
                    m.params.iter().map(|p| p.name.clone()).collect();
                if !m.is_constructor {
                    rewrite_member_access_stmts(
                        &mut m.body,
                        &target,
                        &field_names,
                        &static_names,
                        &param_names,
                        true,
                    );
                } else {
                    let len = m.body.len();
                    if len > 0 {
                        rewrite_member_access_stmts(
                            &mut m.body[..len - 1],
                            &target,
                            &field_names,
                            &static_names,
                            &param_names,
                            false,
                        );
                    }
                    let init_map = extract_ctor_init_map(&m.body);
                    if len > 1 {
                        substitute_ctor_field_reads(&mut m.body[..len - 1], &init_map, &param_names);
                    }
                }
            }
        }
        if !methods.is_empty() {
            lowered_impls.insert(target, methods);
        }
    }

    // 4. Rebuild program.items: drop uninstantiated template structs and base-case variadic overloads
    let variadic_fn_names: HashSet<String> = program
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Function(f) if f.is_variadic => Some(f.name.clone()),
            _ => None,
        })
        .collect();

    let mut new_items = Vec::new();
    let mut emitted_impls = HashSet::new();

    for item in program.items.drain(..) {
        match item {
            Item::Struct(s) => {
                if let Some(ls) = lowered_structs.remove(&s.name) {
                    let sname = ls.name.clone();
                    new_items.push(Item::Struct(ls));
                    if let Some(ms) = lowered_impls.remove(&sname) {
                        emitted_impls.insert(sname.clone());
                        new_items.push(Item::Impl(ImplBlock {
                            target: sname,
                            template_params: Vec::new(),
                            methods: ms,
                        }));
                    }
                }
            }
            Item::Impl(imp) => {
                if emitted_impls.contains(&imp.target) {
                    continue;
                }
                if let Some(ms) = lowered_impls.remove(&imp.target) {
                    emitted_impls.insert(imp.target.clone());
                    new_items.push(Item::Impl(ImplBlock {
                        target: imp.target,
                        template_params: imp.template_params,
                        methods: ms,
                    }));
                }
            }
            Item::Function(f) => {
                // Skip non-variadic base-case overload of a variadic template function (macro handles both!)
                if !f.is_variadic && variadic_fn_names.contains(&f.name) {
                    continue;
                }
                new_items.push(Item::Function(f));
            }
            other => new_items.push(other),
        }
    }

    program.items = new_items;
}

#[allow(clippy::too_many_arguments)]
fn collect_bases_recursive(
    bases: &[BaseSpec],
    derived_name: &str,
    struct_map: &HashMap<String, StructDef>,
    impl_map: &HashMap<String, Vec<FunctionDef>>,
    visited: &mut HashSet<String>,
    seen_fields: &mut HashSet<String>,
    seen_statics: &mut HashSet<String>,
    out_fields: &mut Vec<Field>,
    out_statics: &mut Vec<StaticField>,
    out_ctor_stmts: &mut Vec<Stmt>,
    out_methods: &mut Vec<FunctionDef>,
) {
    for b in bases {
        if !visited.insert(b.name.clone()) {
            continue;
        }
        let Some(base_def) = struct_map.get(&b.name) else {
            continue;
        };
        collect_bases_recursive(
            &base_def.bases,
            derived_name,
            struct_map,
            impl_map,
            visited,
            seen_fields,
            seen_statics,
            out_fields,
            out_statics,
            out_ctor_stmts,
            out_methods,
        );
        for f in &base_def.fields {
            if seen_fields.insert(f.name.clone()) {
                out_fields.push(f.clone());
            }
        }
        for sf in &base_def.static_fields {
            if seen_statics.insert(sf.name.clone()) {
                out_statics.push(sf.clone());
            }
        }
        // Copy non-constructor methods from CRTP templates or polymorphic base classes
        if !base_def.template_params.is_empty() || base_def.is_polymorphic {
            if let Some(bmethods) = impl_map.get(&b.name) {
                for m in bmethods {
                    if m.is_constructor {
                        if !base_def.template_params.is_empty() {
                            for st in &m.body {
                                if !matches!(st, Stmt::Return(Some(Expr::StructLit { .. }))) {
                                    out_ctor_stmts.push(st.clone());
                                }
                            }
                        }
                    } else {
                        let mut cloned = m.clone();
                        rewrite_crtp_this_casts(&mut cloned.body);
                        out_methods.push(cloned);
                    }
                }
            }
        }
        let _ = derived_name;
    }
}

/// Rewrites `static_cast<Derived*>(this)->impl()` into `self.impl()`.
fn rewrite_crtp_this_casts(stmts: &mut [Stmt]) {
    for s in stmts.iter_mut() {
        match s {
            Stmt::ExprStmt(e) | Stmt::TailExpr(e) => rewrite_crtp_expr(e),
            Stmt::Return(Some(e)) => rewrite_crtp_expr(e),
            Stmt::VarDecl { init: Some(e), .. } => rewrite_crtp_expr(e),
            Stmt::Assign { target, value, .. } => {
                rewrite_crtp_expr(target);
                rewrite_crtp_expr(value);
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                rewrite_crtp_expr(cond);
                rewrite_crtp_this_casts(then_branch);
                if let Some(eb) = else_branch {
                    rewrite_crtp_this_casts(eb);
                }
            }
            _ => {}
        }
    }
}

fn rewrite_crtp_expr(expr: &mut Expr) {
    if let Expr::ArrowCall {
        receiver,
        method,
        args,
    } = expr
    {
        if let Expr::Cast { expr: inner, .. } = receiver.as_ref() {
            if matches!(inner.as_ref(), Expr::SelfRef) {
                *expr = Expr::MethodCall {
                    receiver: Box::new(Expr::SelfRef),
                    method: method.clone(),
                    args: args.clone(),
                };
                return;
            }
        }
    }
}

fn resolve_ctor_base_inits(body: &mut [Stmt], fields: &[Field]) {
    if let Some(Stmt::Return(Some(Expr::StructLit {
        fields: ref mut lit_fields,
        ..
    }))) = body.last_mut()
    {
        let mut resolved = Vec::new();
        let mut base_args = Vec::new();
        let mut assigned_names = HashSet::new();
        for (k, v) in lit_fields.drain(..) {
            if k.starts_with("__base__") {
                base_args.push(v);
            } else {
                assigned_names.insert(k.clone());
                resolved.push((k, v));
            }
        }
        // Assign base args to unassigned fields in declaration order
        let mut arg_iter = base_args.into_iter();
        for f in fields {
            if !assigned_names.contains(&f.name) {
                if let Some(val) = arg_iter.next() {
                    resolved.push((f.name.clone(), val));
                }
            }
        }
        *lit_fields = resolved;
    }
}

fn extract_ctor_init_map(body: &[Stmt]) -> HashMap<String, Expr> {
    let mut map = HashMap::new();
    if let Some(Stmt::Return(Some(Expr::StructLit { fields, .. }))) = body.last() {
        for (k, v) in fields {
            map.insert(k.clone(), v.clone());
        }
    }
    map
}

fn substitute_ctor_field_reads(
    stmts: &mut [Stmt],
    init_map: &HashMap<String, Expr>,
    params: &HashSet<String>,
) {
    for s in stmts.iter_mut() {
        match s {
            Stmt::Print { args, .. } => {
                for a in args {
                    subst_ctor_expr(a, init_map, params);
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                subst_ctor_expr(cond, init_map, params);
                substitute_ctor_field_reads(then_branch, init_map, params);
                if let Some(eb) = else_branch {
                    substitute_ctor_field_reads(eb, init_map, params);
                }
            }
            Stmt::ExprStmt(e) | Stmt::Return(Some(e)) | Stmt::Throw(e) => {
                subst_ctor_expr(e, init_map, params);
            }
            _ => {}
        }
    }
}

fn subst_ctor_expr(expr: &mut Expr, init_map: &HashMap<String, Expr>, params: &HashSet<String>) {
    match expr {
        Expr::Ident(n) => {
            if !params.contains(n) {
                if let Some(rep) = init_map.get(n) {
                    *expr = rep.clone();
                }
            }
        }
        Expr::Binary { left, right, .. } => {
            subst_ctor_expr(left, init_map, params);
            subst_ctor_expr(right, init_map, params);
        }
        Expr::Unary { operand, .. } => subst_ctor_expr(operand, init_map, params),
        _ => {}
    }
}

fn rewrite_member_access_stmts(
    stmts: &mut [Stmt],
    struct_name: &str,
    fields: &HashSet<String>,
    statics: &HashSet<String>,
    params: &HashSet<String>,
    allow_self_fields: bool,
) {
    for s in stmts.iter_mut() {
        match s {
            Stmt::VarDecl { init: Some(e), .. } => {
                rewrite_member_expr(e, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::Assign { target, value, .. } => {
                rewrite_member_expr(target, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_expr(value, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::ExprStmt(e) | Stmt::TailExpr(e) | Stmt::Return(Some(e)) | Stmt::Throw(e) => {
                rewrite_member_expr(e, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::Print { args, .. } => {
                for a in args {
                    rewrite_member_expr(a, struct_name, fields, statics, params, allow_self_fields);
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                rewrite_member_expr(cond, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_access_stmts(
                    then_branch,
                    struct_name,
                    fields,
                    statics,
                    params,
                    allow_self_fields,
                );
                if let Some(eb) = else_branch {
                    rewrite_member_access_stmts(
                        eb,
                        struct_name,
                        fields,
                        statics,
                        params,
                        allow_self_fields,
                    );
                }
            }
            Stmt::While { cond, body } | Stmt::DoWhile { body, cond } => {
                rewrite_member_expr(cond, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_access_stmts(body, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::ForRange { start, end, body, .. } => {
                rewrite_member_expr(start, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_expr(end, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_access_stmts(body, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::ForEach {
                iterable: iter,
                body,
                ..
            } => {
                rewrite_member_expr(iter, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_access_stmts(body, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::ForCStyle {
                init,
                cond,
                step,
                body,
            } => {
                if let Some(i) = init {
                    rewrite_member_access_stmts(
                        std::slice::from_mut(i.as_mut()),
                        struct_name,
                        fields,
                        statics,
                        params,
                        allow_self_fields,
                    );
                }
                if let Some(c) = cond {
                    rewrite_member_expr(c, struct_name, fields, statics, params, allow_self_fields);
                }
                if let Some(st) = step {
                    rewrite_member_access_stmts(
                        std::slice::from_mut(st.as_mut()),
                        struct_name,
                        fields,
                        statics,
                        params,
                        allow_self_fields,
                    );
                }
                rewrite_member_access_stmts(body, struct_name, fields, statics, params, allow_self_fields);
            }
            Stmt::Block(body) | Stmt::Loop { body } => {
                rewrite_member_access_stmts(body, struct_name, fields, statics, params, allow_self_fields);
            }
            _ => {}
        }
    }
}

fn rewrite_member_expr(
    expr: &mut Expr,
    struct_name: &str,
    fields: &HashSet<String>,
    statics: &HashSet<String>,
    params: &HashSet<String>,
    allow_self_fields: bool,
) {
    match expr {
        Expr::Ident(n) => {
            if statics.contains(n) {
                *expr = Expr::StaticFieldRef {
                    ty: struct_name.to_string(),
                    field: n.clone(),
                };
            } else if allow_self_fields && fields.contains(n) && !params.contains(n) {
                *expr = Expr::FieldAccess {
                    object: Box::new(Expr::SelfRef),
                    field: n.clone(),
                };
            }
        }
        Expr::Binary { left, right, .. } => {
            rewrite_member_expr(left, struct_name, fields, statics, params, allow_self_fields);
            rewrite_member_expr(right, struct_name, fields, statics, params, allow_self_fields);
        }
        Expr::Unary { operand, .. }
        | Expr::Cast { expr: operand, .. }
        | Expr::IncDec { target: operand, .. } => {
            rewrite_member_expr(operand, struct_name, fields, statics, params, allow_self_fields);
        }
        Expr::Call { func, args } => {
            rewrite_member_expr(func, struct_name, fields, statics, params, allow_self_fields);
            for a in args {
                rewrite_member_expr(a, struct_name, fields, statics, params, allow_self_fields);
            }
        }
        Expr::StaticCall { args, .. } | Expr::TupleLit(args) | Expr::EnumVariant { args, .. } => {
            for a in args {
                rewrite_member_expr(a, struct_name, fields, statics, params, allow_self_fields);
            }
        }
        Expr::Index { object, index } => {
            rewrite_member_expr(object, struct_name, fields, statics, params, allow_self_fields);
            rewrite_member_expr(index, struct_name, fields, statics, params, allow_self_fields);
        }
        Expr::StructLit { fields: sfields, .. } => {
            for (_, v) in sfields {
                rewrite_member_expr(v, struct_name, fields, statics, params, allow_self_fields);
            }
        }
        Expr::VecLit { elements, repeat } => {
            for e in elements {
                rewrite_member_expr(e, struct_name, fields, statics, params, allow_self_fields);
            }
            if let Some((v, c)) = repeat {
                rewrite_member_expr(v, struct_name, fields, statics, params, allow_self_fields);
                rewrite_member_expr(c, struct_name, fields, statics, params, allow_self_fields);
            }
        }
        Expr::SomeExpr(inner) | Expr::AddrOf(inner) | Expr::Move(inner) => {
            rewrite_member_expr(inner, struct_name, fields, statics, params, allow_self_fields);
        }
        Expr::New { args, placement, .. } => {
            for a in args {
                rewrite_member_expr(a, struct_name, fields, statics, params, allow_self_fields);
            }
            if let Some(p) = placement {
                rewrite_member_expr(p, struct_name, fields, statics, params, allow_self_fields);
            }
        }
        Expr::MethodCall { receiver, args, .. } | Expr::ArrowCall { receiver, args, .. } => {
            rewrite_member_expr(receiver, struct_name, fields, statics, params, allow_self_fields);
            for a in args {
                rewrite_member_expr(a, struct_name, fields, statics, params, allow_self_fields);
            }
        }
        Expr::FieldAccess { object, .. } | Expr::ArrowAccess { object, .. } => {
            rewrite_member_expr(object, struct_name, fields, statics, params, allow_self_fields);
        }
        Expr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            rewrite_member_expr(cond, struct_name, fields, statics, params, allow_self_fields);
            rewrite_member_expr(
                then_expr,
                struct_name,
                fields,
                statics,
                params,
                allow_self_fields,
            );
            rewrite_member_expr(
                else_expr,
                struct_name,
                fields,
                statics,
                params,
                allow_self_fields,
            );
        }
        _ => {}
    }
}
