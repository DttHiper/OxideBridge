use crate::ir::{EnumVariantKind, Item, Program, Stmt, Type};
use std::fmt::Write;

/// Produces a human-readable summary of the IR for `oxide-bridge dump-ir`.
pub fn format_ir(program: &Program) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Program ({} top-level items)", program.items.len());
    for item in &program.items {
        match item {
            Item::Const(c) => {
                let _ = writeln!(out, "  const {}: {}", c.name, fmt_type(&c.ty));
            }
            Item::TypeAlias { name, ty } => {
                let _ = writeln!(out, "  type {} = {}", name, fmt_type(ty));
            }
            Item::GlobalVar { name, ty, .. } => {
                let _ = writeln!(out, "  global {}: {}", name, fmt_type(ty));
            }
            Item::Struct(s) => {
                let _ = writeln!(out, "  struct {} ({} fields)", s.name, s.fields.len());
                for f in &s.fields {
                    let _ = writeln!(out, "    {}: {}", f.name, fmt_type(&f.ty));
                }
            }
            Item::Enum(e) => {
                let _ = writeln!(out, "  enum {} ({} variants)", e.name, e.variants.len());
                for v in &e.variants {
                    match &v.fields {
                        EnumVariantKind::Unit => {
                            let _ = writeln!(out, "    {}", v.name);
                        }
                        EnumVariantKind::Tuple(tys) => {
                            let ts: Vec<String> = tys.iter().map(fmt_type).collect();
                            let _ = writeln!(out, "    {}({})", v.name, ts.join(", "));
                        }
                        EnumVariantKind::Struct(fields) => {
                            let fs: Vec<String> = fields
                                .iter()
                                .map(|f| format!("{}: {}", f.name, fmt_type(&f.ty)))
                                .collect();
                            let _ = writeln!(out, "    {} {{ {} }}", v.name, fs.join(", "));
                        }
                    }
                }
            }
            Item::Impl(imp) => {
                let _ = writeln!(out, "  impl {} ({} methods)", imp.target, imp.methods.len());
                for m in &imp.methods {
                    let _ = writeln!(
                        out,
                        "    fn {}({} params) -> {} [{} stmts]",
                        m.name,
                        m.params.len(),
                        fmt_type(&m.return_type),
                        count_stmts(&m.body)
                    );
                }
            }
            Item::Function(f) => {
                let _ = writeln!(
                    out,
                    "  fn {}({} params) -> {} [{} stmts]",
                    f.name,
                    f.params.len(),
                    fmt_type(&f.return_type),
                    count_stmts(&f.body)
                );
            }
        }
    }
    out
}

fn count_stmts(stmts: &[Stmt]) -> usize {
    stmts.len()
}

pub fn fmt_type(ty: &Type) -> String {
    match ty {
        Type::Void => "()".to_string(),
        Type::Bool => "bool".to_string(),
        Type::Char => "char".to_string(),
        Type::I8 => "i8".to_string(),
        Type::I16 => "i16".to_string(),
        Type::I32 => "i32".to_string(),
        Type::I64 => "i64".to_string(),
        Type::ISize => "isize".to_string(),
        Type::U8 => "u8".to_string(),
        Type::U16 => "u16".to_string(),
        Type::U32 => "u32".to_string(),
        Type::U64 => "u64".to_string(),
        Type::USize => "usize".to_string(),
        Type::F32 => "f32".to_string(),
        Type::F64 => "f64".to_string(),
        Type::String => "String".to_string(),
        Type::Vec(inner) => format!("Vec<{}>", fmt_type(inner)),
        Type::HashMap(k, v) => format!("HashMap<{}, {}>", fmt_type(k), fmt_type(v)),
        Type::BTreeMap(k, v) => format!("BTreeMap<{}, {}>", fmt_type(k), fmt_type(v)),
        Type::Option(inner) => format!("Option<{}>", fmt_type(inner)),
        Type::Result(ok, err) => format!("Result<{}, {}>", fmt_type(ok), fmt_type(err)),
        Type::Ref { inner, mutable } => {
            if *mutable {
                format!("&mut {}", fmt_type(inner))
            } else {
                format!("&{}", fmt_type(inner))
            }
        }
        Type::RawPtr { inner, mutable } => {
            if *mutable {
                format!("*mut {}", fmt_type(inner))
            } else {
                format!("*const {}", fmt_type(inner))
            }
        }
        Type::StaticStr => "&'static str".to_string(),
        Type::StrSlice { lifetime } => match lifetime {
            Some(lt) => format!("&{} str", lt),
            None => "&str".to_string(),
        },
        Type::Slice { inner, mutable, lifetime } => {
            let lt = lifetime.as_deref().map(|l| format!("{} ", l)).unwrap_or_default();
            if *mutable {
                format!("&{}mut [{}]", lt, fmt_type(inner))
            } else {
                format!("&{}[{}]", lt, fmt_type(inner))
            }
        }
        Type::Cow { inner, lifetime } => {
            let lt = lifetime.as_deref().unwrap_or("'a");
            format!("Cow<{}, {}>", lt, fmt_type(inner))
        }
        Type::FnPtr { params, ret } => {
            let ps: Vec<String> = params.iter().map(fmt_type).collect();
            format!("fn({}) -> {}", ps.join(", "), fmt_type(ret))
        }
        Type::Array(inner, len) => match len {
            Some(n) => format!("[{}; {}]", fmt_type(inner), n),
            None => format!("[{}]", fmt_type(inner)),
        },
        Type::MaybeUninit(inner) => format!("MaybeUninit<{}>", fmt_type(inner)),
        Type::RValRef(inner) => format!("{}&&", fmt_type(inner)),
        Type::FnType { params, ret } => {
            let ps: Vec<String> = params.iter().map(fmt_type).collect();
            format!("Fn({}) -> {}", ps.join(", "), fmt_type(ret))
        }
        Type::BoxedByteArray(n) => format!("Box<[u8; {}]>", n),
        Type::Queue(inner) => format!("VecDeque<{}>", fmt_type(inner)),
        Type::Mutex => "Mutex".to_string(),
        Type::MutexOf(inner) => format!("Mutex<{}>", fmt_type(inner)),
        Type::Arc(inner) => format!("Arc<{}>", fmt_type(inner)),
        Type::Atomic(inner) => format!("Atomic<{}>", fmt_type(inner)),
        Type::CondVar => "Condvar".to_string(),
        Type::Thread => "JoinHandle".to_string(),
        Type::UniquePtr(inner) => format!("Box<{}>", fmt_type(inner)),
        Type::SharedPtr(inner) => format!("Rc<{}>", fmt_type(inner)),
        Type::MemberFnPtr { class_name, .. } => format!("{}::*", class_name),
        Type::BTreeSet(inner) => format!("BTreeSet<{}>", fmt_type(inner)),
        Type::HashSet(inner) => format!("HashSet<{}>", fmt_type(inner)),
        Type::Deque(inner) => format!("VecDeque<{}>", fmt_type(inner)),
        Type::Stack(inner) => format!("Stack<{}>", fmt_type(inner)),
        Type::PriorityQueue(inner) => format!("BinaryHeap<{}>", fmt_type(inner)),
        Type::StringStream => "StringStream".to_string(),
        Type::Variant(_) => "Variant".to_string(),
        Type::GenericNamed(n, _) => format!("{}<...>", n),
        Type::Tuple(tys) => {
            let parts: Vec<String> = tys.iter().map(fmt_type).collect();
            format!("({})", parts.join(", "))
        }
        Type::Named(n) => n.clone(),
        Type::Auto => "auto".to_string(),
    }
}
