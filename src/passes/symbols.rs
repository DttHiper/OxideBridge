use crate::ir::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct FunctionSig {
    pub params: Vec<Type>,
    pub defaults: Vec<Option<Expr>>,
    pub return_type: Type,
    pub receiver: Receiver,
    pub is_c_variadic: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SymbolTable {
    pub structs: HashMap<String, StructDef>,
    pub enums: HashMap<String, EnumDef>,
    pub functions: HashMap<String, FunctionSig>,
    pub methods: HashMap<(String, String), FunctionSig>,
    pub conv_methods: HashMap<(String, String), String>,
    pub has_op_comma: bool,
}

impl SymbolTable {
    pub fn from_program(program: &Program) -> Self {
        let mut syms = Self::default();
        for item in &program.items {
            match item {
                Item::Struct(s) => {
                    if !s.is_forward_decl {
                        syms.structs.insert(s.name.clone(), s.clone());
                    }
                }
                Item::Enum(e) => {
                    syms.enums.insert(e.name.clone(), e.clone());
                }
                Item::Function(f) => {
                    if f.operator_op.as_deref() == Some(",") {
                        syms.has_op_comma = true;
                    }
                    syms.functions.insert(
                        f.name.clone(),
                        FunctionSig {
                            params: f.params.iter().map(|p| p.ty.clone()).collect(),
                            defaults: f.params.iter().map(|p| p.default_val.clone()).collect(),
                            return_type: f.return_type.clone(),
                            receiver: f.receiver,
                            is_c_variadic: f.is_c_variadic,
                        },
                    );
                }
                Item::Impl(imp) => {
                    for m in &imp.methods {
                        if let Some(ref ct) = m.conv_target {
                            syms.conv_methods
                                .insert((imp.target.clone(), format!("{:?}", ct)), m.name.clone());
                        }
                        syms.methods.insert(
                            (imp.target.clone(), m.name.clone()),
                            FunctionSig {
                                params: m.params.iter().map(|p| p.ty.clone()).collect(),
                                defaults: m.params.iter().map(|p| p.default_val.clone()).collect(),
                                return_type: m.return_type.clone(),
                                receiver: m.receiver,
                                is_c_variadic: m.is_c_variadic,
                            },
                        );
                    }
                }
                Item::Const(_) | Item::TypeAlias { .. } | Item::GlobalVar { .. } => {}
            }
        }
        syms
    }

    pub fn is_unit_only_enum(&self, name: &str) -> bool {
        self.enums
            .get(name)
            .is_some_and(|e| e.variants.iter().all(|v| matches!(v.fields, EnumVariantKind::Unit)))
    }
}
