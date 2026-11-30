use crate::diagnostics::TranspileError;
use crate::frontend::cpp::lexer::{Token, TokenKind};
use crate::ir::*;
use std::collections::HashSet;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    known_types: HashSet<String>,
    template_params_in_scope: HashSet<String>,
    in_coroutine_fn: bool,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self::new_with_known_types(tokens, HashSet::new())
    }

    pub fn new_with_known_types(tokens: Vec<Token>, known_types: HashSet<String>) -> Self {
        Self {
            tokens,
            pos: 0,
            known_types,
            template_params_in_scope: HashSet::new(),
            in_coroutine_fn: false,
        }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn peek_at(&self, offset: usize) -> &TokenKind {
        self.tokens
            .get(self.pos + offset)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !matches!(tok.kind, TokenKind::Eof) {
            self.pos += 1;
        }
        tok
    }

    fn check(&self, kind: &TokenKind) -> bool {
        self.peek_kind() == kind
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, msg: &str) -> Result<Token, TranspileError> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            Err(TranspileError::new(
                "cpp-parser",
                format!("{}, found {:?}", msg, self.peek_kind()),
                Some(self.peek().span),
            ))
        }
    }

    fn expect_ident(&mut self, msg: &str) -> Result<String, TranspileError> {
        match self.peek_kind().clone() {
            TokenKind::Ident(s) => {
                self.advance();
                Ok(s)
            }
            _ => Err(TranspileError::new(
                "cpp-parser",
                format!("{}, found {:?}", msg, self.peek_kind()),
                Some(self.peek().span),
            )),
        }
    }

    fn err(&self, msg: impl Into<String>) -> TranspileError {
        TranspileError::new("cpp-parser", msg, Some(self.peek().span))
    }

    pub fn parse_program(&mut self) -> Result<Program, TranspileError> {
        let mut items = Vec::new();
        self.parse_items_until(&TokenKind::Eof, &mut items)?;
        Ok(Program { items })
    }

    fn parse_items_until(
        &mut self,
        stop_tok: &TokenKind,
        items: &mut Vec<Item>,
    ) -> Result<(), TranspileError> {
        while !self.check(stop_tok) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Semi) {
                continue;
            }
            if self.eat(&TokenKind::KwNamespace) {
                let _ns_name = self.expect_ident("Expected namespace name")?;
                self.expect(&TokenKind::LBrace, "Expected '{' after namespace")?;
                self.parse_items_until(&TokenKind::RBrace, items)?;
                self.expect(&TokenKind::RBrace, "Expected '}' closing namespace")?;
                continue;
            }
            if self.check(&TokenKind::KwUsing) {
                if self.looks_like_using_alias() {
                    if let Some(alias) = self.parse_using_alias()? {
                        items.push(alias);
                    }
                } else {
                    self.skip_until_semi();
                }
                continue;
            }
            if self.check(&TokenKind::KwTypedef) {
                if let Some(alias) = self.parse_typedef()? {
                    items.push(alias);
                }
                continue;
            }

            let (template_params, is_variadic) = if self.check(&TokenKind::KwTemplate) {
                self.parse_template_header()?
            } else {
                (Vec::new(), false)
            };

            let prev_tparams = self.template_params_in_scope.clone();
            for tp in &template_params {
                self.template_params_in_scope.insert(tp.clone());
            }

            match self.peek_kind() {
                TokenKind::KwUnion => {
                    let sdef = self.parse_union()?;
                    self.known_types.insert(sdef.name.clone());
                    items.push(Item::Struct(sdef));
                }
                TokenKind::KwStruct | TokenKind::KwClass => {
                    let is_class = self.check(&TokenKind::KwClass);
                    let (sdef, methods) = self.parse_struct_or_class(is_class, template_params)?;
                    let name = sdef.name.clone();
                    self.known_types.insert(name.clone());
                    items.push(Item::Struct(sdef));
                    if !methods.is_empty() {
                        items.push(Item::Impl(ImplBlock {
                            target: name,
                            template_params: Vec::new(),
                            methods,
                        }));
                    }
                }
                TokenKind::KwEnum => {
                    let edef = self.parse_enum()?;
                    self.known_types.insert(edef.name.clone());
                    items.push(Item::Enum(edef));
                }
                _ => {
                    if (self.check(&TokenKind::KwConst) || self.check(&TokenKind::KwConstexpr))
                        && self.looks_like_const_decl()
                    {
                        items.push(Item::Const(self.parse_global_const()?));
                    } else if self.looks_like_global_var_decl() {
                        items.push(self.parse_global_var()?);
                    } else if matches!(self.peek_kind(), TokenKind::Ident(_))
                        && matches!(self.peek_at(1), TokenKind::ColonColon)
                        && (matches!(self.peek_at(2), TokenKind::Tilde)
                            || matches!((self.peek_kind(), self.peek_at(2)), (TokenKind::Ident(a), TokenKind::Ident(b)) if a == b))
                    {
                        // Out-of-line constructor or destructor: `Class::Class(...)` / `Class::~Class()`
                        let class_name = self.expect_ident("Expected class name")?;
                        self.expect(&TokenKind::ColonColon, "Expected '::'")?;
                        if self.eat(&TokenKind::Tilde) {
                            let _ = self.expect_ident("Expected destructor name")?;
                            self.expect(&TokenKind::LParen, "Expected '('")?;
                            self.expect(&TokenKind::RParen, "Expected ')'")?;
                            let _ = self.eat(&TokenKind::KwNoexcept);
                            if !self.eat(&TokenKind::Semi) {
                                let dbody = self.parse_block()?;
                                items.push(Item::Impl(ImplBlock {
                                    target: class_name,
                                    template_params: Vec::new(),
                                    methods: vec![FunctionDef {
                                        name: "~destructor".to_string(),
                                        receiver: Receiver::MutRef,
                                        params: Vec::new(),
                                        return_type: Type::Void,
                                        body: dbody,
                                        is_pub: false,
                                        is_const_method: false,
                                        is_constructor: false,
                                        is_move_ctor: false,
                                        is_virtual: false,
                                        is_override: false,
                                        template_params: Vec::new(),
                                        is_variadic: false,
                                        lifetime_params: Vec::new(),
                                        is_c_variadic: false,
                                        is_coroutine: false,
                                        operator_op: None,
                                        conv_target: None,
                                        is_static: false,
                                        is_inline: false,
                                        is_extern: false,
                                        is_test: false,
                                        test_suite: None,
                                    }],
                                }));
                            }
                        } else if let Some(ctor) = self.parse_constructor(&class_name, &[], true)? {
                            items.push(Item::Impl(ImplBlock {
                                target: class_name,
                                template_params: Vec::new(),
                                methods: vec![ctor],
                            }));
                        }
                    } else if let Some(item) =
                        self.parse_free_item(template_params, is_variadic)?
                    {
                        items.push(item);
                    }
                }
            }

            self.template_params_in_scope = prev_tparams;
        }
        Ok(())
    }

    fn looks_like_using_alias(&self) -> bool {
        matches!(self.peek_at(1), TokenKind::Ident(_)) && matches!(self.peek_at(2), TokenKind::Eq)
    }

    fn parse_using_alias(&mut self) -> Result<Option<Item>, TranspileError> {
        self.expect(&TokenKind::KwUsing, "Expected 'using'")?;
        let name = self.expect_ident("Expected alias name")?;
        self.expect(&TokenKind::Eq, "Expected '=' in using alias")?;
        let ret = self.parse_type()?;
        // Check function pointer syntax: `void(*)(int, void*)`
        if self.check(&TokenKind::LParen) && matches!(self.peek_at(1), TokenKind::Star) {
            self.advance(); // (
            self.advance(); // *
            self.expect(&TokenKind::RParen, "Expected ')' after (*)")?;
            let (params, _) = self.parse_params()?;
            self.expect(&TokenKind::Semi, "Expected ';' after using alias")?;
            self.known_types.insert(name.clone());
            return Ok(Some(Item::TypeAlias {
                name,
                ty: Type::FnPtr {
                    params: params.into_iter().map(|p| p.ty).collect(),
                    ret: Box::new(ret),
                },
            }));
        }
        self.expect(&TokenKind::Semi, "Expected ';' after using alias")?;
        self.known_types.insert(name.clone());
        Ok(Some(Item::TypeAlias { name, ty: ret }))
    }

    fn looks_like_global_var_decl(&self) -> bool {
        // e.g. `Logger global_log("Global");`, `extern int g_total;`, `int g_total = 0;`
        let mut i = 0usize;
        let mut has_storage = false;
        while matches!(
            self.peek_at(i),
            TokenKind::KwExtern | TokenKind::KwStatic | TokenKind::KwInline
        ) {
            has_storage = true;
            i += 1;
        }

        // Known user struct/class/enum/alias type
        if let TokenKind::Ident(tname) = self.peek_at(i) {
            if self.known_types.contains(tname) && matches!(self.peek_at(i + 1), TokenKind::Ident(_)) {
                match self.peek_at(i + 2) {
                    TokenKind::Eq | TokenKind::Semi => return true,
                    TokenKind::LParen => {
                        let mut j = i + 3;
                        let mut depth = 1i32;
                        while depth > 0 {
                            match self.peek_at(j) {
                                TokenKind::LParen => depth += 1,
                                TokenKind::RParen => depth -= 1,
                                TokenKind::Eof => return false,
                                _ => {}
                            }
                            j += 1;
                        }
                        return matches!(self.peek_at(j), TokenKind::Semi);
                    }
                    _ => {}
                }
            }
        }

        // Primitive / std global variable: `[extern|static] <type> <ident> (=|;)`
        let is_prim_start = matches!(
            self.peek_at(i),
            TokenKind::KwInt
                | TokenKind::KwLong
                | TokenKind::KwShort
                | TokenKind::KwChar
                | TokenKind::KwBool
                | TokenKind::KwFloat
                | TokenKind::KwDouble
                | TokenKind::KwUnsigned
                | TokenKind::KwSigned
                | TokenKind::KwSizeT
                | TokenKind::KwPtrdiffT
                | TokenKind::KwInt8T
                | TokenKind::KwInt16T
                | TokenKind::KwInt32T
                | TokenKind::KwInt64T
                | TokenKind::KwUint8T
                | TokenKind::KwUint16T
                | TokenKind::KwUint32T
                | TokenKind::KwUint64T
        ) || (matches!(self.peek_at(i), TokenKind::Ident(s) if s == "std")
            && matches!(self.peek_at(i + 1), TokenKind::ColonColon));

        if !is_prim_start && !has_storage {
            return false;
        }
        // Skip type tokens to find `<ident> (=|;)` and reject `<ident> (` (functions).
        let mut j = i;
        let mut angle_depth = 0usize;
        while j < 24 {
            match self.peek_at(j) {
                TokenKind::Eof | TokenKind::LBrace | TokenKind::Semi => return false,
                TokenKind::Lt => angle_depth += 1,
                TokenKind::Gt => angle_depth = angle_depth.saturating_sub(1),
                TokenKind::Shr => angle_depth = angle_depth.saturating_sub(2),
                TokenKind::Ident(_) if angle_depth == 0 => {
                    if matches!(self.peek_at(j + 1), TokenKind::ColonColon) {
                        if j > i {
                            // e.g. `int Worker::created_count = 0;` -> let `parse_free_item` handle it
                            return false;
                        }
                        j += 2;
                        continue;
                    }
                    if matches!(self.peek_at(j + 1), TokenKind::Lt) {
                        j += 1;
                        continue;
                    }
                    if matches!(self.peek_at(j + 1), TokenKind::Eq | TokenKind::Semi) {
                        return true;
                    }
                    if matches!(self.peek_at(j + 1), TokenKind::LParen) {
                        return false;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        false
    }

    fn parse_global_var(&mut self) -> Result<Item, TranspileError> {
        let mut is_extern = false;
        let mut is_static = false;
        loop {
            if self.eat(&TokenKind::KwExtern) {
                is_extern = true;
            } else if self.eat(&TokenKind::KwStatic) {
                is_static = true;
            } else if self.eat(&TokenKind::KwInline) {
                // ignore inline on var
            } else {
                break;
            }
        }
        let ty = self.parse_type()?;
        let name = self.expect_ident("Expected global variable name")?;
        let init = if self.check(&TokenKind::LParen) {
            let args = self.parse_paren_args()?;
            let tname = match &ty {
                Type::Named(n) => n.clone(),
                _ => "Unknown".to_string(),
            };
            Expr::StaticCall {
                ty: tname,
                method: "new".to_string(),
                args,
            }
        } else if self.eat(&TokenKind::Eq) {
            self.parse_expr()?
        } else {
            default_expr_for_type(&ty)
        };
        self.expect(&TokenKind::Semi, "Expected ';' after global variable")?;
        Ok(Item::GlobalVar {
            name,
            ty,
            init,
            is_extern,
            is_static,
        })
    }

    fn parse_union(&mut self) -> Result<StructDef, TranspileError> {
        self.expect(&TokenKind::KwUnion, "Expected 'union'")?;
        let name = self.expect_ident("Expected union name")?;
        self.known_types.insert(name.clone());
        self.expect(&TokenKind::LBrace, "Expected '{' in union")?;

        let mut fields = Vec::new();
        let mut bitfield_group: Option<BitFieldGroup> = None;

        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::KwStruct) {
                self.expect(&TokenKind::LBrace, "Expected '{' in anonymous union struct")?;
                let mut bfields = Vec::new();
                while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
                    let bty = self.parse_type()?;
                    let bname = self.expect_ident("Expected bitfield name")?;
                    self.expect(&TokenKind::Colon, "Expected ':' in bitfield")?;
                    let bits = match self.peek_kind().clone() {
                        TokenKind::IntLit(n) => {
                            self.advance();
                            n as u32
                        }
                        _ => return Err(self.err("Expected integer bit width")),
                    };
                    self.expect(&TokenKind::Semi, "Expected ';' after bitfield")?;
                    bfields.push(BitField {
                        name: bname,
                        ty: bty,
                        bits,
                    });
                }
                self.expect(&TokenKind::RBrace, "Expected '}' after anonymous struct")?;
                let group_name = self.expect_ident("Expected field name for anonymous struct")?;
                self.expect(&TokenKind::Semi, "Expected ';' after anonymous struct field")?;
                let (backing_field, backing_ty) = fields
                    .first()
                    .map(|f: &Field| (f.name.clone(), f.ty.clone()))
                    .unwrap_or_else(|| ("raw".to_string(), Type::U32));
                bitfield_group = Some(BitFieldGroup {
                    group_name,
                    backing_field,
                    backing_ty,
                    fields: bfields,
                });
            } else {
                let ty = self.parse_type()?;
                let fname = self.expect_ident("Expected union field name")?;
                self.expect(&TokenKind::Semi, "Expected ';' after union field")?;
                fields.push(Field {
                    name: fname,
                    ty,
                    is_pub: true,
                    default_init: None,
                });
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after union")?;
        let _ = self.eat(&TokenKind::Semi);

        Ok(StructDef {
            name,
            fields,
            bases: Vec::new(),
            static_fields: Vec::new(),
            destructor: None,
            template_params: Vec::new(),
            is_polymorphic: false,
            poly_root: None,
            bitfield_group,
            is_self_ref_pinned: false,
            is_generator: false,
            generator_yield_ty: None,
            is_forward_decl: false,
            is_repr_c: false,
        })
    }

    fn parse_template_header(&mut self) -> Result<(Vec<String>, bool), TranspileError> {
        self.expect(&TokenKind::KwTemplate, "Expected 'template'")?;
        self.expect(&TokenKind::Lt, "Expected '<' after template")?;
        let mut params = Vec::new();
        let mut is_variadic = false;
        let mut depth = 1usize;

        while depth > 0 && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::KwTypename) || self.eat(&TokenKind::KwClass) {
                if self.eat(&TokenKind::Ellipsis) {
                    is_variadic = true;
                }
                if let TokenKind::Ident(name) = self.peek_kind().clone() {
                    self.advance();
                    params.push(name);
                }
                if self.eat(&TokenKind::Eq) {
                    let mut inner_depth = 0usize;
                    while !self.check(&TokenKind::Eof) {
                        match self.peek_kind() {
                            TokenKind::Lt => {
                                inner_depth += 1;
                                self.advance();
                            }
                            TokenKind::Gt => {
                                if inner_depth == 0 {
                                    break;
                                }
                                inner_depth -= 1;
                                self.advance();
                            }
                            TokenKind::Shr => {
                                if inner_depth >= 2 {
                                    inner_depth -= 2;
                                    self.advance();
                                } else if inner_depth == 1 {
                                    self.tokens[self.pos].kind = TokenKind::Gt;
                                    break;
                                } else {
                                    break;
                                }
                            }
                            TokenKind::Comma if inner_depth == 0 => break,
                            _ => {
                                self.advance();
                            }
                        }
                    }
                }
                let _ = self.eat(&TokenKind::Comma);
            } else if self.eat(&TokenKind::Gt) {
                depth -= 1;
            } else if self.check(&TokenKind::Shr) {
                if depth >= 2 {
                    depth -= 2;
                    self.advance();
                } else {
                    depth = 0;
                    self.tokens[self.pos].kind = TokenKind::Gt;
                    self.advance();
                }
            } else {
                self.advance();
            }
        }
        Ok((params, is_variadic))
    }

    fn parse_typedef(&mut self) -> Result<Option<Item>, TranspileError> {
        self.expect(&TokenKind::KwTypedef, "Expected 'typedef'")?;
        let ret = self.parse_type()?;
        if self.eat(&TokenKind::LParen) {
            self.expect(&TokenKind::Star, "Expected '*' in function pointer typedef")?;
            let name = self.expect_ident("Expected typedef name")?;
            self.expect(&TokenKind::RParen, "Expected ')' after typedef name")?;
            let params = self.parse_params()?.0;
            self.expect(&TokenKind::Semi, "Expected ';' after typedef")?;
            self.known_types.insert(name.clone());
            return Ok(Some(Item::TypeAlias {
                name,
                ty: Type::FnPtr {
                    params: params.into_iter().map(|p| p.ty).collect(),
                    ret: Box::new(ret),
                },
            }));
        }
        let name = self.expect_ident("Expected typedef alias name")?;
        self.expect(&TokenKind::Semi, "Expected ';' after typedef")?;
        self.known_types.insert(name.clone());
        Ok(Some(Item::TypeAlias { name, ty: ret }))
    }

    fn skip_until_semi(&mut self) {
        while !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Semi) {
                break;
            }
            self.advance();
        }
    }

    fn looks_like_const_decl(&self) -> bool {
        let mut idx = self.pos;
        while let Some(tok) = self.tokens.get(idx) {
            match tok.kind {
                TokenKind::Semi | TokenKind::Eq => return true,
                TokenKind::LParen | TokenKind::LBrace | TokenKind::Eof => return false,
                _ => idx += 1,
            }
        }
        false
    }

    fn parse_global_const(&mut self) -> Result<ConstDef, TranspileError> {
        let _ = self.eat(&TokenKind::KwConstexpr) || self.eat(&TokenKind::KwConst);
        let ty = self.parse_type()?;
        let name = self.expect_ident("Expected constant name")?;
        self.expect(&TokenKind::Eq, "Expected '=' in global const")?;
        let value = self.parse_expr()?;
        self.expect(&TokenKind::Semi, "Expected ';' after global const")?;
        Ok(ConstDef { name, ty, value })
    }

    fn parse_struct_or_class(
        &mut self,
        is_class: bool,
        template_params: Vec<String>,
    ) -> Result<(StructDef, Vec<FunctionDef>), TranspileError> {
        self.advance(); // struct or class
        let name = self.expect_ident("Expected struct/class name")?;
        self.known_types.insert(name.clone());

        if self.eat(&TokenKind::Semi) {
            return Ok((
                StructDef {
                    name,
                    fields: Vec::new(),
                    bases: Vec::new(),
                    static_fields: Vec::new(),
                    destructor: None,
                    template_params,
                    is_polymorphic: false,
                    poly_root: None,
                    bitfield_group: None,
                    is_self_ref_pinned: false,
                    is_generator: false,
                    generator_yield_ty: None,
                    is_forward_decl: true,
                    is_repr_c: false,
                },
                Vec::new(),
            ));
        }

        let mut bases = Vec::new();
        if self.eat(&TokenKind::Colon) {
            loop {
                let mut is_virtual = false;
                loop {
                    if self.eat(&TokenKind::KwVirtual) {
                        is_virtual = true;
                    } else if self.eat(&TokenKind::KwPublic)
                        || self.eat(&TokenKind::KwPrivate)
                        || self.eat(&TokenKind::KwProtected)
                    {
                    } else {
                        break;
                    }
                }
                let mut bname = self.expect_ident("Expected base class name")?;
                while self.eat(&TokenKind::ColonColon) {
                    bname = self.expect_ident("Expected qualified base class name")?;
                }
                let mut targs = Vec::new();
                if self.eat(&TokenKind::Lt) {
                    loop {
                        targs.push(self.parse_type()?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    if self.check(&TokenKind::Shr) {
                        self.tokens[self.pos].kind = TokenKind::Gt;
                    } else {
                        self.expect(&TokenKind::Gt, "Expected '>' in base template args")?;
                    }
                }
                bases.push(BaseSpec {
                    name: bname,
                    template_args: targs,
                    is_virtual,
                });
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }

        self.expect(&TokenKind::LBrace, "Expected '{' in struct/class")?;

        let mut is_pub = !is_class;
        let mut fields = Vec::new();
        let mut static_fields = Vec::new();
        let mut methods = Vec::new();
        let mut destructor: Option<Vec<Stmt>> = None;
        let mut is_polymorphic = false;
        let mut is_generator = false;
        let mut generator_yield_ty: Option<Type> = None;

        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::KwPublic) {
                self.expect(&TokenKind::Colon, "Expected ':' after public")?;
                is_pub = true;
                continue;
            }
            if self.eat(&TokenKind::KwPrivate) || self.eat(&TokenKind::KwProtected) {
                self.expect(&TokenKind::Colon, "Expected ':' after access specifier")?;
                is_pub = false;
                continue;
            }

            // Nested struct (e.g. `struct promise_type { ... };` in C++20 coroutine Generator)
            if self.eat(&TokenKind::KwStruct) {
                let nested_name = self.expect_ident("Expected nested struct name")?;
                if nested_name == "promise_type" {
                    is_generator = true;
                    generator_yield_ty = Some(Type::I32);
                }
                self.skip_brace_block()?;
                let _ = self.eat(&TokenKind::Semi);
                continue;
            }

            let is_virtual = self.eat(&TokenKind::KwVirtual);
            if is_virtual {
                is_polymorphic = true;
            }

            // Destructor
            if self.eat(&TokenKind::Tilde) {
                let _dname = self.expect_ident("Expected class name after '~'")?;
                self.expect(&TokenKind::LParen, "Expected '(' in destructor")?;
                self.expect(&TokenKind::RParen, "Expected ')' in destructor")?;
                let _ = self.eat(&TokenKind::KwNoexcept);
                if self.eat(&TokenKind::Semi) {
                    continue;
                }
                if self.eat(&TokenKind::Eq) {
                    let _ = self.eat(&TokenKind::KwDefault);
                    self.expect(&TokenKind::Semi, "Expected ';' after = default")?;
                } else {
                    let dbody = self.parse_block()?;
                    destructor = Some(dbody);
                }
                continue;
            }

            // Constructor: `[explicit] ClassName(...)`
            let _ = self.eat(&TokenKind::KwExplicit);
            if matches!(self.peek_kind(), TokenKind::Ident(id) if id == &name)
                && matches!(self.peek_at(1), TokenKind::LParen)
            {
                if let Some(ctor) = self.parse_constructor(&name, &bases, is_pub)? {
                    methods.push(ctor);
                }
                continue;
            }

            // Conversion operator: `operator int() const { return v; }`
            if self.check(&TokenKind::KwOperator) {
                self.advance(); // operator
                let conv_ty = self.parse_type()?;
                self.expect(&TokenKind::LParen, "Expected '(' in conversion operator")?;
                self.expect(&TokenKind::RParen, "Expected ')' in conversion operator")?;
                let is_const = self.eat(&TokenKind::KwConst);
                let _ = self.eat(&TokenKind::KwNoexcept);
                let body = self.parse_block()?;
                let mname = match &conv_ty {
                    Type::I32 => "to_i32".to_string(),
                    Type::I64 => "to_i64".to_string(),
                    Type::F64 => "to_f64".to_string(),
                    Type::Bool => "to_bool".to_string(),
                    _ => "to_conv".to_string(),
                };
                methods.push(FunctionDef {
                    name: mname,
                    receiver: if is_const { Receiver::Ref } else { Receiver::MutRef },
                    params: Vec::new(),
                    return_type: conv_ty.clone(),
                    body,
                    is_pub,
                    is_const_method: is_const,
                    is_constructor: false,
                    is_move_ctor: false,
                    is_virtual: false,
                    is_override: false,
                    template_params: Vec::new(),
                    is_variadic: false,
                    lifetime_params: Vec::new(),
                    is_c_variadic: false,
                    is_coroutine: false,
                    operator_op: None,
                    conv_target: Some(conv_ty),
                    is_static: false,
                    is_inline: false,
                    is_extern: false,
                    is_test: false,
                    test_suite: None,
                });
                continue;
            }

            let is_static = self.eat(&TokenKind::KwStatic);
            let _is_inline = self.eat(&TokenKind::KwInline);
            let mut ty = self.parse_type()?;

            let (member_name, operator_op) = if self.eat(&TokenKind::KwOperator) {
                let op_sym = match self.peek_kind() {
                    TokenKind::Plus => {
                        self.advance();
                        "+"
                    }
                    TokenKind::Minus => {
                        self.advance();
                        "-"
                    }
                    TokenKind::Star => {
                        self.advance();
                        "*"
                    }
                    TokenKind::EqEq => {
                        self.advance();
                        "=="
                    }
                    _ => return Err(self.err("Unsupported operator overload")),
                };
                let mname = match op_sym {
                    "+" => "op_add",
                    "-" => "op_sub",
                    "*" => "op_mul",
                    "==" => "op_eq",
                    _ => "op_other",
                };
                (mname.to_string(), Some(op_sym.to_string()))
            } else {
                (self.expect_ident("Expected member name")?, None)
            };

            if self.check(&TokenKind::LParen) {
                let (params, is_c_var) = self.parse_params()?;
                let is_const = self.eat(&TokenKind::KwConst);
                let _ = self.eat(&TokenKind::KwNoexcept);
                let is_override = self.eat(&TokenKind::KwOverride);
                if is_override {
                    is_polymorphic = true;
                }
                if self.eat(&TokenKind::Eq) {
                    // Pure virtual `= 0`
                    let _ = self.eat(&TokenKind::IntLit(0));
                    is_polymorphic = true;
                }
                if self.eat(&TokenKind::Semi) {
                    if params.iter().any(|p| p.default_val.is_some()) {
                        let receiver = if is_static {
                            Receiver::None
                        } else if is_const {
                            Receiver::Ref
                        } else {
                            Receiver::MutRef
                        };
                        methods.push(FunctionDef {
                            name: member_name,
                            receiver,
                            params,
                            return_type: ty,
                            body: Vec::new(),
                            is_pub,
                            is_const_method: is_const,
                            is_constructor: false,
                            is_move_ctor: false,
                            is_virtual,
                            is_override,
                            template_params: Vec::new(),
                            is_variadic: false,
                            lifetime_params: Vec::new(),
                            is_c_variadic: is_c_var,
                            is_coroutine: false,
                            operator_op,
                            conv_target: None,
                            is_static,
                            is_inline: false,
                            is_extern: true,
                            is_test: false,
                            test_suite: None,
                        });
                    }
                    continue;
                }
                let body = self.parse_block()?;
                let receiver = if is_static {
                    Receiver::None
                } else if is_const {
                    Receiver::Ref
                } else {
                    Receiver::MutRef
                };
                methods.push(FunctionDef {
                    name: member_name,
                    receiver,
                    params,
                    return_type: ty,
                    body,
                    is_pub,
                    is_const_method: is_const,
                    is_constructor: false,
                    is_move_ctor: false,
                    is_virtual,
                    is_override,
                    template_params: Vec::new(),
                    is_variadic: false,
                    lifetime_params: Vec::new(),
                    is_c_variadic: is_c_var,
                    is_coroutine: false,
                    operator_op,
                    conv_target: None,
                    is_static,
                    is_inline: false,
                    is_extern: false,
                    is_test: false,
                    test_suite: None,
                });
            } else {
                if self.eat(&TokenKind::LBracket) {
                    let arr_len = match self.peek_kind().clone() {
                        TokenKind::IntLit(n) => {
                            self.advance();
                            Some(n as usize)
                        }
                        _ => None,
                    };
                    self.expect(&TokenKind::RBracket, "Expected ']' in field array")?;
                    ty = Type::Array(Box::new(ty), arr_len);
                }
                let init_val = if self.eat(&TokenKind::Eq) {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Semi, "Expected ';' after field")?;
                if is_static {
                    static_fields.push(StaticField {
                        name: member_name,
                        ty,
                        init: init_val.unwrap_or(Expr::IntLit(0)),
                    });
                } else {
                    fields.push(Field {
                        name: member_name,
                        ty,
                        is_pub,
                        default_init: init_val,
                    });
                }
            }
        }

        self.expect(&TokenKind::RBrace, "Expected '}' after struct/class")?;
        let _ = self.eat(&TokenKind::Semi);
        Ok((
            StructDef {
                name,
                fields,
                bases,
                static_fields,
                destructor,
                template_params,
                is_polymorphic,
                poly_root: None,
                bitfield_group: None,
                is_self_ref_pinned: false,
                is_generator,
                generator_yield_ty,
                is_forward_decl: false,
            is_repr_c: false,
            },
            methods,
        ))
    }

    fn skip_brace_block(&mut self) -> Result<(), TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{'")?;
        let mut depth = 1usize;
        while depth > 0 && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::LBrace) {
                depth += 1;
            } else if self.eat(&TokenKind::RBrace) {
                depth -= 1;
            } else {
                self.advance();
            }
        }
        Ok(())
    }

    fn parse_constructor(
        &mut self,
        class_name: &str,
        bases: &[BaseSpec],
        is_pub: bool,
    ) -> Result<Option<FunctionDef>, TranspileError> {
        self.advance(); // class_name
        let params = self.parse_params()?.0;
        let _ = self.eat(&TokenKind::KwNoexcept);
        if self.eat(&TokenKind::Semi) {
            if params.iter().any(|p| p.default_val.is_some()) {
                return Ok(Some(FunctionDef {
                    name: "new".to_string(),
                    receiver: Receiver::None,
                    params,
                    return_type: Type::Named(class_name.to_string()),
                    body: Vec::new(),
                    is_pub,
                    is_const_method: false,
                    is_constructor: true,
                    is_move_ctor: false,
                    is_virtual: false,
                    is_override: false,
                    template_params: Vec::new(),
                    is_variadic: false,
                    lifetime_params: Vec::new(),
                    is_c_variadic: false,
                    is_coroutine: false,
                    operator_op: None,
                    conv_target: None,
                    is_static: false,
                    is_inline: false,
                    is_extern: true,
                    is_test: false,
                    test_suite: None,
                }));
            }
            return Ok(None);
        }
        let is_move_ctor = params.len() == 1
            && matches!(&params[0].ty, Type::RValRef(inner) if matches!(inner.as_ref(), Type::Named(n) if n == class_name));

        let base_names: HashSet<&str> = bases.iter().map(|b| b.name.as_str()).collect();
        let mut init_fields = Vec::new();
        let mut base_inits = Vec::new();

        if self.eat(&TokenKind::Colon) {
            loop {
                let mut target = self.expect_ident("Expected member initializer name")?;
                while self.eat(&TokenKind::ColonColon) {
                    target = self.expect_ident("Expected qualified initializer name")?;
                }
                let args = self.parse_paren_args()?;
                if matches!(
                    target.as_str(),
                    "runtime_error" | "logic_error" | "invalid_argument" | "out_of_range" | "exception"
                ) {
                    // std::exception base initializer: no Rust struct field needed
                } else if base_names.contains(target.as_str()) || self.known_types.contains(&target) {
                    base_inits.push((target, args));
                } else if let Some(val) = args.into_iter().next() {
                    init_fields.push((target, val));
                }
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        let mut body = self.parse_block()?;

        if init_fields.is_empty() {
            let mut remaining = Vec::new();
            for s in body {
                if let Stmt::Assign {
                    target:
                        Expr::FieldAccess {
                            ref object,
                            ref field,
                        }
                        | Expr::ArrowAccess {
                            ref object,
                            ref field,
                        },
                    op: AssignOp::Assign,
                    ref value,
                } = s
                {
                    if matches!(**object, Expr::SelfRef) {
                        init_fields.push((field.clone(), value.clone()));
                        continue;
                    }
                }
                remaining.push(s);
            }
            body = remaining;
        }

        for (bname, bargs) in base_inits {
            for (idx, arg) in bargs.into_iter().enumerate() {
                init_fields.push((format!("__base__{}_{}", bname, idx), arg));
            }
        }

        body.push(Stmt::Return(Some(Expr::StructLit {
            name: class_name.to_string(),
            fields: init_fields,
        })));

        let ctor_name = if is_move_ctor {
            "new_move".to_string()
        } else {
            "new".to_string()
        };

        Ok(Some(FunctionDef {
            name: ctor_name,
            receiver: Receiver::None,
            params,
            return_type: Type::Named(class_name.to_string()),
            body,
            is_pub,
            is_const_method: false,
            is_constructor: true,
            is_move_ctor,
            is_virtual: false,
            is_override: false,
            template_params: Vec::new(),
            is_variadic: false,
            lifetime_params: Vec::new(),
            is_c_variadic: false,
            is_coroutine: false,
            operator_op: None,
            conv_target: None,
            is_static: false,
            is_inline: false,
            is_extern: false,
            is_test: false,
            test_suite: None,
        }))
    }

    fn parse_enum(&mut self) -> Result<EnumDef, TranspileError> {
        self.expect(&TokenKind::KwEnum, "Expected 'enum'")?;
        let _ = self.eat(&TokenKind::KwClass);
        let name = self.expect_ident("Expected enum name")?;
        self.expect(&TokenKind::LBrace, "Expected '{' in enum")?;
        let mut variants = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let vname = self.expect_ident("Expected enum variant name")?;
            if self.eat(&TokenKind::Eq) {
                let _ = self.parse_expr()?;
            }
            variants.push(EnumVariant {
                name: vname,
                fields: EnumVariantKind::Unit,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after enum")?;
        let _ = self.eat(&TokenKind::Semi);
        Ok(EnumDef { name, variants, is_repr_c: false })
    }

    fn parse_free_item(
        &mut self,
        template_params: Vec<String>,
        is_variadic: bool,
    ) -> Result<Option<Item>, TranspileError> {
        let mut is_static = false;
        let mut is_inline = false;
        let mut is_extern = false;
        loop {
            if self.eat(&TokenKind::KwStatic) {
                is_static = true;
            } else if self.eat(&TokenKind::KwInline) {
                is_inline = true;
            } else if self.eat(&TokenKind::KwExtern) {
                is_extern = true;
            } else {
                break;
            }
        }

        if let TokenKind::Ident(macro_name) = self.peek_kind().clone() {
            if matches!(macro_name.as_str(), "TEST" | "TEST_F" | "TEST_CASE")
                && matches!(self.peek_at(1), TokenKind::LParen)
            {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '('")?;
                let (suite, raw_name) = if macro_name == "TEST_CASE" {
                    let desc = match self.peek_kind().clone() {
                        TokenKind::StringLit(s) => {
                            self.advance();
                            s
                        }
                        _ => self.expect_ident("Expected test case description")?,
                    };
                    if self.eat(&TokenKind::Comma) {
                        while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                            self.advance();
                        }
                    }
                    ("Catch2".to_string(), desc)
                } else {
                    let suite = self.expect_ident("Expected test suite name")?;
                    self.expect(&TokenKind::Comma, "Expected ',' in TEST(Suite, Name)")?;
                    let tname = self.expect_ident("Expected test name")?;
                    (suite, tname)
                };
                self.expect(&TokenKind::RParen, "Expected ')'")?;
                let body = self.parse_block()?;
                let mut clean_name: String = raw_name
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
                    .collect();
                while clean_name.contains("__") {
                    clean_name = clean_name.replace("__", "_");
                }
                let clean_name = clean_name.trim_matches('_').to_string();
                let fn_name = if clean_name.is_empty() {
                    "test_case".to_string()
                } else if clean_name.starts_with(|c: char| c.is_ascii_digit()) {
                    format!("test_{}", clean_name)
                } else {
                    clean_name
                };
                return Ok(Some(Item::Function(FunctionDef {
                    name: fn_name,
                    receiver: Receiver::None,
                    params: Vec::new(),
                    return_type: Type::Void,
                    body,
                    is_pub: false,
                    is_const_method: false,
                    is_constructor: false,
                    is_move_ctor: false,
                    is_virtual: false,
                    is_override: false,
                    template_params: Vec::new(),
                    is_variadic: false,
                    lifetime_params: Vec::new(),
                    is_c_variadic: false,
                    is_coroutine: false,
                    operator_op: None,
                    conv_target: None,
                    is_static: false,
                    is_inline: false,
                    is_extern: false,
                    is_test: true,
                    test_suite: Some(suite),
                })));
            }
        }
        let return_type = self.parse_type()?;

        // Check out-of-line method or static field: `RetType ClassName::member...`
        if matches!(self.peek_kind(), TokenKind::Ident(_))
            && matches!(self.peek_at(1), TokenKind::ColonColon)
        {
            let class_name = self.expect_ident("Expected class name")?;
            self.expect(&TokenKind::ColonColon, "Expected '::'")?;
            let method_name = self.expect_ident("Expected method name")?;
            if self.eat(&TokenKind::Eq) {
                let init = self.parse_expr()?;
                self.expect(&TokenKind::Semi, "Expected ';' after out-of-line static field")?;
                return Ok(Some(Item::GlobalVar {
                    name: format!("__static_field__{}__{}", class_name, method_name),
                    ty: return_type,
                    init,
                    is_extern: false,
                    is_static: false,
                }));
            }
            if self.eat(&TokenKind::Semi) {
                let init = default_expr_for_type(&return_type);
                return Ok(Some(Item::GlobalVar {
                    name: format!("__static_field__{}__{}", class_name, method_name),
                    ty: return_type,
                    init,
                    is_extern: false,
                    is_static: false,
                }));
            }
            let (params, is_c_variadic) = self.parse_params()?;
            let is_const = self.eat(&TokenKind::KwConst);
            let _ = self.eat(&TokenKind::KwNoexcept);
            if self.eat(&TokenKind::Semi) {
                return Ok(None);
            }
            let body = self.parse_block()?;
            let receiver = if is_const { Receiver::Ref } else { Receiver::MutRef };
            return Ok(Some(Item::Impl(ImplBlock {
                target: class_name,
                template_params: Vec::new(),
                methods: vec![FunctionDef {
                    name: method_name,
                    receiver,
                    params,
                    return_type,
                    body,
                    is_pub: true,
                    is_const_method: is_const,
                    is_constructor: false,
                    is_move_ctor: false,
                    is_virtual: false,
                    is_override: false,
                    template_params,
                    lifetime_params: Vec::new(),
                    is_variadic,
                    is_c_variadic,
                    is_coroutine: false,
                    operator_op: None,
                    conv_target: None,
                    is_static: false,
                    is_inline,
                    is_extern,
                    is_test: false,
                    test_suite: None,
                }],
            })));
        }

        let (name, operator_op) = if self.eat(&TokenKind::KwOperator) {
            if self.eat(&TokenKind::Comma) {
                ("op_comma".to_string(), Some(",".to_string()))
            } else {
                return Err(self.err("Unsupported free operator overload"));
            }
        } else {
            (self.expect_ident("Expected function name")?, None)
        };

        let (params, is_c_variadic) = self.parse_params()?;
        let _ = self.eat(&TokenKind::KwNoexcept);
        if self.eat(&TokenKind::Semi) {
            return Ok(None);
        }
        self.in_coroutine_fn = false;
        let body = self.parse_block()?;
        let is_coroutine = self.in_coroutine_fn;
        self.in_coroutine_fn = false;

        Ok(Some(Item::Function(FunctionDef {
            name,
            receiver: Receiver::None,
            params,
            return_type,
            body,
            is_pub: !is_static,
            is_const_method: false,
            is_constructor: false,
            is_move_ctor: false,
            is_virtual: false,
            is_override: false,
            template_params,
            lifetime_params: Vec::new(),
            is_variadic,
            is_c_variadic,
            is_coroutine,
            operator_op,
            conv_target: None,
            is_static,
            is_inline,
            is_extern,
            is_test: false,
            test_suite: None,
        })))
    }

    fn parse_params(&mut self) -> Result<(Vec<Param>, bool), TranspileError> {
        self.expect(&TokenKind::LParen, "Expected '('")?;
        let mut params = Vec::new();
        let mut is_c_variadic = false;

        while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Ellipsis) {
                is_c_variadic = true;
                break;
            }
            let ty = self.parse_type()?;
            // Check pointer-to-member parameter: `int (Base::*fn)(int) const`
            if self.check(&TokenKind::LParen)
                && matches!(self.peek_at(1), TokenKind::Ident(_))
                && matches!(self.peek_at(2), TokenKind::ColonColon)
            {
                let (mfn_ty, mfn_name) = self.parse_member_fn_ptr_tail(ty)?;
                params.push(Param {
                    name: mfn_name,
                    ty: mfn_ty,
                    mutable: false,
                    default_val: None,
                });
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                continue;
            }

            let _ = self.eat(&TokenKind::Ellipsis);
            let pname = if matches!(self.peek_kind(), TokenKind::Ident(_)) {
                self.expect_ident("Expected parameter name")?
            } else {
                format!("_arg{}", params.len())
            };
            let default_val = if self.eat(&TokenKind::Eq) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            params.push(Param {
                name: pname,
                ty,
                mutable: false,
                default_val,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "Expected ')'")?;
        Ok((params, is_c_variadic))
    }

    fn parse_member_fn_ptr_tail(&mut self, ret: Type) -> Result<(Type, String), TranspileError> {
        self.expect(&TokenKind::LParen, "Expected '('")?;
        let class_name = self.expect_ident("Expected class name in member pointer")?;
        self.expect(&TokenKind::ColonColon, "Expected '::'")?;
        self.expect(&TokenKind::Star, "Expected '*'")?;
        let var_name = self.expect_ident("Expected member pointer variable name")?;
        self.expect(&TokenKind::RParen, "Expected ')'")?;
        let param_tys = self.parse_params()?.0.into_iter().map(|p| p.ty).collect();
        let is_const = self.eat(&TokenKind::KwConst);
        Ok((
            Type::MemberFnPtr {
                class_name,
                params: param_tys,
                ret: Box::new(ret),
                is_const,
            },
            var_name,
        ))
    }

    fn is_type_start(&self) -> bool {
        match self.peek_kind() {
            TokenKind::KwInt
            | TokenKind::KwLong
            | TokenKind::KwShort
            | TokenKind::KwChar
            | TokenKind::KwBool
            | TokenKind::KwFloat
            | TokenKind::KwDouble
            | TokenKind::KwVoid
            | TokenKind::KwUnsigned
            | TokenKind::KwSigned
            | TokenKind::KwAuto
            | TokenKind::KwConst
            | TokenKind::KwConstexpr
            | TokenKind::KwStatic
            | TokenKind::KwAlignas
            | TokenKind::KwVaList
            | TokenKind::KwSizeT
            | TokenKind::KwPtrdiffT
            | TokenKind::KwInt8T
            | TokenKind::KwInt16T
            | TokenKind::KwInt32T
            | TokenKind::KwInt64T
            | TokenKind::KwUint8T
            | TokenKind::KwUint16T
            | TokenKind::KwUint32T
            | TokenKind::KwUint64T => true,
            TokenKind::Ident(s) => {
                if s == "std" && matches!(self.peek_at(1), TokenKind::ColonColon) {
                    if let TokenKind::Ident(sub) = self.peek_at(2) {
                        return matches!(
                            sub.as_str(),
                            "string"
                                | "vector"
                                | "unordered_map"
                                | "map"
                                | "set"
                                | "unordered_set"
                                | "deque"
                                | "stack"
                                | "priority_queue"
                                | "stringstream"
                                | "ostringstream"
                                | "variant"
                                | "tuple"
                                | "optional"
                                | "pair"
                                | "exception"
                                | "queue"
                                | "mutex"
                                | "condition_variable"
                                | "thread"
                                | "lock_guard"
                                | "unique_lock"
                                | "atomic"
                                | "atomic_int"
                                | "atomic_bool"
                                | "atomic_size_t"
                                | "atomic_int64_t"
                                | "atomic_uint64_t"
                                | "function"
                                | "unique_ptr"
                                | "shared_ptr"
                                | "array"
                                | "coroutine_handle"
                                | "ptrdiff_t"
                                | "size_t"
                        );
                    }
                    if matches!(self.peek_at(2), TokenKind::KwPtrdiffT | TokenKind::KwSizeT) {
                        return true;
                    }
                    return false;
                }
                // Namespace-qualified type like `Math::Num`
                if matches!(self.peek_at(1), TokenKind::ColonColon) {
                    if let TokenKind::Ident(sub) = self.peek_at(2) {
                        if self.known_types.contains(sub) {
                            return true;
                        }
                    }
                }
                matches!(
                    s.as_str(),
                    "string" | "vector" | "unordered_map" | "map" | "set" | "optional" | "pair" | "queue" | "array"
                ) || self.known_types.contains(s)
                    || self.template_params_in_scope.contains(s)
            }
            _ => false,
        }
    }

    fn parse_type(&mut self) -> Result<Type, TranspileError> {
        let is_const = self.eat(&TokenKind::KwConst) || self.eat(&TokenKind::KwConstexpr);

        let base = match self.peek_kind().clone() {
            TokenKind::KwVoid => {
                self.advance();
                Type::Void
            }
            TokenKind::KwBool => {
                self.advance();
                Type::Bool
            }
            TokenKind::KwChar => {
                self.advance();
                Type::Char
            }
            TokenKind::KwFloat => {
                self.advance();
                Type::F32
            }
            TokenKind::KwDouble => {
                self.advance();
                Type::F64
            }
            TokenKind::KwAuto => {
                self.advance();
                Type::Auto
            }
            TokenKind::KwSizeT => {
                self.advance();
                Type::USize
            }
            TokenKind::KwPtrdiffT => {
                self.advance();
                Type::ISize
            }
            TokenKind::KwInt8T => {
                self.advance();
                Type::I8
            }
            TokenKind::KwInt16T => {
                self.advance();
                Type::I16
            }
            TokenKind::KwInt32T | TokenKind::KwInt => {
                self.advance();
                Type::I32
            }
            TokenKind::KwInt64T => {
                self.advance();
                Type::I64
            }
            TokenKind::KwUint8T => {
                self.advance();
                Type::U8
            }
            TokenKind::KwUint16T => {
                self.advance();
                Type::U16
            }
            TokenKind::KwUint32T => {
                self.advance();
                Type::U32
            }
            TokenKind::KwUint64T => {
                self.advance();
                Type::U64
            }
            TokenKind::KwShort => {
                self.advance();
                let _ = self.eat(&TokenKind::KwInt);
                Type::I16
            }
            TokenKind::KwLong => {
                self.advance();
                let _ = self.eat(&TokenKind::KwLong);
                let _ = self.eat(&TokenKind::KwInt);
                Type::I64
            }
            TokenKind::KwUnsigned => {
                self.advance();
                if self.eat(&TokenKind::KwLong) {
                    let _ = self.eat(&TokenKind::KwLong);
                    Type::U64
                } else if self.eat(&TokenKind::KwShort) {
                    Type::U16
                } else if self.eat(&TokenKind::KwChar) {
                    Type::U8
                } else {
                    let _ = self.eat(&TokenKind::KwInt);
                    Type::U32
                }
            }
            TokenKind::KwSigned => {
                self.advance();
                if self.eat(&TokenKind::KwLong) {
                    let _ = self.eat(&TokenKind::KwLong);
                    Type::I64
                } else {
                    let _ = self.eat(&TokenKind::KwInt);
                    Type::I32
                }
            }
            TokenKind::Ident(mut name) => {
                self.advance();
                while self.eat(&TokenKind::ColonColon) {
                    if name == "std" {
                        if self.eat(&TokenKind::KwPtrdiffT) {
                            return Ok(Type::ISize);
                        }
                        if self.eat(&TokenKind::KwSizeT) {
                            return Ok(Type::USize);
                        }
                    }
                    name = self.expect_ident("Expected type after '::'")?;
                }
                if name == "function" && self.eat(&TokenKind::Lt) {
                    let ret = self.parse_type()?;
                    self.expect(&TokenKind::LParen, "Expected '(' in std::function")?;
                    let mut fparams = Vec::new();
                    while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                        fparams.push(self.parse_type()?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "Expected ')' in std::function")?;
                    if self.check(&TokenKind::Shr) {
                        self.tokens[self.pos].kind = TokenKind::Gt;
                    } else {
                        self.expect(&TokenKind::Gt, "Expected '>' closing std::function")?;
                    }
                    return Ok(Type::FnType {
                        params: fparams,
                        ret: Box::new(ret),
                    });
                }
                if name == "array" && self.eat(&TokenKind::Lt) {
                    let elem = self.parse_type()?;
                    self.expect(&TokenKind::Comma, "Expected ',' in std::array")?;
                    let len = match self.peek_kind().clone() {
                        TokenKind::IntLit(n) => {
                            self.advance();
                            Some(n as usize)
                        }
                        _ => None,
                    };
                    if self.check(&TokenKind::Shr) {
                        self.tokens[self.pos].kind = TokenKind::Gt;
                    } else {
                        self.expect(&TokenKind::Gt, "Expected '>' closing std::array")?;
                    }
                    return Ok(Type::Array(Box::new(elem), len));
                }
                if self.eat(&TokenKind::Lt) {
                    let first_is_const = self.check(&TokenKind::KwConst);
                    let mut args = vec![self.parse_type()?];
                    while self.eat(&TokenKind::Comma) {
                        args.push(self.parse_type()?);
                    }
                    if self.check(&TokenKind::Shr) {
                        self.tokens[self.pos].kind = TokenKind::Gt;
                    } else {
                        self.expect(&TokenKind::Gt, "Expected '>' closing template type")?;
                    }
                    match name.as_str() {
                        "vector" if args.len() == 1 => Type::Vec(Box::new(args.remove(0))),
                        "span" if args.len() == 1 => Type::Slice {
                            inner: Box::new(args.remove(0)),
                            mutable: !first_is_const,
                            lifetime: None,
                        },
                        "queue" if args.len() == 1 => Type::Queue(Box::new(args.remove(0))),
                        "deque" if args.len() == 1 => Type::Deque(Box::new(args.remove(0))),
                        "stack" if args.len() == 1 => Type::Stack(Box::new(args.remove(0))),
                        "priority_queue" if args.len() == 1 => {
                            Type::PriorityQueue(Box::new(args.remove(0)))
                        }
                        "set" if args.len() == 1 => Type::BTreeSet(Box::new(args.remove(0))),
                        "unordered_set" if args.len() == 1 => {
                            Type::HashSet(Box::new(args.remove(0)))
                        }
                        "optional" if args.len() == 1 => Type::Option(Box::new(args.remove(0))),
                        "unique_ptr" if args.len() == 1 => Type::UniquePtr(Box::new(args.remove(0))),
                        "shared_ptr" if args.len() == 1 => Type::SharedPtr(Box::new(args.remove(0))),
                        "atomic" if args.len() == 1 => Type::Atomic(Box::new(args.remove(0))),
                        "lock_guard" | "unique_lock" => Type::Named(name),
                        "unordered_map" if args.len() == 2 => {
                            let v = args.pop().unwrap();
                            let k = args.pop().unwrap();
                            Type::HashMap(Box::new(k), Box::new(v))
                        }
                        "map" if args.len() == 2 => {
                            let v = args.pop().unwrap();
                            let k = args.pop().unwrap();
                            Type::BTreeMap(Box::new(k), Box::new(v))
                        }
                        "pair" | "tuple" => Type::Tuple(args),
                        "variant" => Type::Variant(args),
                        _ => Type::GenericNamed(name, args),
                    }
                } else {
                    match name.as_str() {
                        "string" => Type::String,
                        "string_view" => Type::StrSlice { lifetime: None },
                        "stringstream" | "ostringstream" => Type::StringStream,
                        "mutex" => Type::Mutex,
                        "condition_variable" => Type::CondVar,
                        "thread" => Type::Thread,
                        "atomic_int" => Type::Atomic(Box::new(Type::I32)),
                        "atomic_bool" => Type::Atomic(Box::new(Type::Bool)),
                        "atomic_size_t" => Type::Atomic(Box::new(Type::USize)),
                        "atomic_int64_t" => Type::Atomic(Box::new(Type::I64)),
                        "atomic_uint64_t" => Type::Atomic(Box::new(Type::U64)),
                        _ => Type::Named(name),
                    }
                }
            }
            _ => return Err(self.err(format!("Expected C++ type, found {:?}", self.peek_kind()))),
        };

        let _ = self.eat(&TokenKind::KwConst);
        if self.eat(&TokenKind::Star) {
            if is_const && base == Type::Char {
                return Ok(Type::StaticStr);
            }
            return Ok(Type::RawPtr {
                inner: Box::new(base),
                mutable: !is_const,
            });
        }
        if self.eat(&TokenKind::AndAnd) {
            return Ok(Type::RValRef(Box::new(base)));
        }
        if self.eat(&TokenKind::Amp) {
            return Ok(Type::Ref {
                inner: Box::new(base),
                mutable: !is_const,
            });
        }
        Ok(base)
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{'")?;
        let mut stmts = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Semi) {
                continue;
            }
            self.parse_stmt_into(&mut stmts)?;
        }
        self.expect(&TokenKind::RBrace, "Expected '}'")?;
        Ok(stmts)
    }

    fn parse_stmt_into(&mut self, out: &mut Vec<Stmt>) -> Result<(), TranspileError> {
        if self.is_type_start() && !self.is_cout_stmt() {
            let decls = self.parse_var_decls()?;
            self.expect(&TokenKind::Semi, "Expected ';' after variable declaration")?;
            out.extend(decls);
            return Ok(());
        }
        if let Some(s) = self.parse_stmt_opt()? {
            out.push(s);
        }
        Ok(())
    }

    fn parse_stmt(&mut self) -> Result<Stmt, TranspileError> {
        Ok(self.parse_stmt_opt()?.unwrap_or(Stmt::Block(Vec::new())))
    }

    fn parse_stmt_opt(&mut self) -> Result<Option<Stmt>, TranspileError> {
        match self.peek_kind() {
            TokenKind::LBrace => Ok(Some(Stmt::Block(self.parse_block()?))),
            TokenKind::KwIf => Ok(Some(self.parse_if()?)),
            TokenKind::KwWhile => Ok(Some(self.parse_while()?)),
            TokenKind::KwDo => Ok(Some(self.parse_do_while()?)),
            TokenKind::KwFor => Ok(Some(self.parse_for()?)),
            TokenKind::KwSwitch => Ok(Some(self.parse_switch()?)),
            TokenKind::KwTry => Ok(Some(self.parse_try_catch()?)),
            TokenKind::KwCoYield => {
                self.advance();
                self.in_coroutine_fn = true;
                let e = self.parse_expr()?;
                self.expect(&TokenKind::Semi, "Expected ';' after co_yield")?;
                Ok(Some(Stmt::CoYield(e)))
            }
            TokenKind::KwVaStart | TokenKind::KwVaEnd => {
                self.advance();
                let _ = self.parse_paren_args()?;
                self.expect(&TokenKind::Semi, "Expected ';' after va_start/va_end")?;
                Ok(None)
            }
            TokenKind::KwThrow => {
                self.advance();
                let e = self.parse_expr()?;
                self.expect(&TokenKind::Semi, "Expected ';' after throw")?;
                Ok(Some(Stmt::Throw(e)))
            }
            TokenKind::KwDelete => {
                self.advance();
                let e = self.parse_expr()?;
                self.expect(&TokenKind::Semi, "Expected ';' after delete")?;
                Ok(Some(Stmt::Delete(e)))
            }
            TokenKind::KwReturn => {
                self.advance();
                if self.eat(&TokenKind::Semi) {
                    Ok(Some(Stmt::Return(None)))
                } else {
                    let e = self.parse_expr()?;
                    self.expect(&TokenKind::Semi, "Expected ';' after return")?;
                    Ok(Some(Stmt::Return(Some(e))))
                }
            }
            TokenKind::KwBreak => {
                self.advance();
                self.expect(&TokenKind::Semi, "Expected ';' after break")?;
                Ok(Some(Stmt::Break))
            }
            TokenKind::KwContinue => {
                self.advance();
                self.expect(&TokenKind::Semi, "Expected ';' after continue")?;
                Ok(Some(Stmt::Continue))
            }
            _ => {
                if self.is_type_start() && !self.is_cout_stmt() {
                    let mut decls = self.parse_var_decls()?;
                    self.expect(&TokenKind::Semi, "Expected ';' after variable declaration")?;
                    return Ok(Some(decls.remove(0)));
                }
                if self.is_cout_stmt() {
                    return Ok(Some(self.parse_cout_stmt()?));
                }
                let stmt = self.parse_expr_stmt_inner()?;
                self.expect(&TokenKind::Semi, "Expected ';' after statement")?;
                Ok(Some(stmt))
            }
        }
    }

    fn parse_do_while(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwDo, "Expected 'do'")?;
        let body = if self.check(&TokenKind::LBrace) {
            self.parse_block()?
        } else {
            vec![self.parse_stmt()?]
        };
        self.expect(&TokenKind::KwWhile, "Expected 'while' after do block")?;
        self.expect(&TokenKind::LParen, "Expected '(' after while")?;
        let cond = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "Expected ')' after do-while condition")?;
        self.expect(&TokenKind::Semi, "Expected ';' after do-while")?;
        Ok(Stmt::DoWhile { body, cond })
    }

    fn parse_try_catch(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwTry, "Expected 'try'")?;
        let try_body = self.parse_block()?;
        self.expect(&TokenKind::KwCatch, "Expected 'catch' after try block")?;
        let (catch_type, catch_var) = self.parse_catch_param()?;
        let catch_body = self.parse_block()?;
        let mut extra_catches = Vec::new();
        while self.eat(&TokenKind::KwCatch) {
            let (ty, var) = self.parse_catch_param()?;
            let body = self.parse_block()?;
            extra_catches.push(CatchClause { ty, var, body });
        }
        Ok(Stmt::TryCatch {
            try_body,
            catch_type,
            catch_var,
            catch_body,
            extra_catches,
        })
    }

    fn parse_catch_param(&mut self) -> Result<(Option<String>, Option<String>), TranspileError> {
        self.expect(&TokenKind::LParen, "Expected '(' after catch")?;
        if self.eat(&TokenKind::Ellipsis) {
            self.expect(&TokenKind::RParen, "Expected ')' after catch parameter")?;
            return Ok((None, None));
        }
        let ty = self.parse_type()?;
        let ty_name = match &ty {
            Type::Ref { inner, .. } | Type::RawPtr { inner, .. } => match inner.as_ref() {
                Type::Named(n) => Some(n.clone()),
                _ => None,
            },
            Type::Named(n) => Some(n.clone()),
            _ => None,
        };
        let var = if matches!(self.peek_kind(), TokenKind::Ident(_)) {
            Some(self.expect_ident("Expected catch variable")?)
        } else {
            None
        };
        self.expect(&TokenKind::RParen, "Expected ')' after catch parameter")?;
        Ok((ty_name, var))
    }

    fn parse_var_decls(&mut self) -> Result<Vec<Stmt>, TranspileError> {
        if self.eat(&TokenKind::KwVaList) {
            let name = self.expect_ident("Expected va_list variable name")?;
            return Ok(vec![Stmt::VaListInit(name)]);
        }

        if self.eat(&TokenKind::KwAlignas) {
            self.expect(&TokenKind::LParen, "Expected '(' after alignas")?;
            let aligned_ty = self.parse_type()?;
            self.expect(&TokenKind::RParen, "Expected ')' after alignas type")?;
            let _storage_ty = self.parse_type()?;
            let name = self.expect_ident("Expected aligned buffer name")?;
            if self.eat(&TokenKind::LBracket) {
                while !self.check(&TokenKind::RBracket) && !self.check(&TokenKind::Eof) {
                    self.advance();
                }
                self.expect(&TokenKind::RBracket, "Expected ']' in buffer decl")?;
            }
            return Ok(vec![Stmt::VarDecl {
                name,
                ty: Type::MaybeUninit(Box::new(aligned_ty)),
                mutable: true,
                init: None,
            }]);
        }

        let is_static_local = self.eat(&TokenKind::KwStatic);

        if self.check(&TokenKind::KwAuto) && matches!(self.peek_at(1), TokenKind::LBracket) {
            self.advance();
            self.advance();
            let mut vars = Vec::new();
            while !self.check(&TokenKind::RBracket) && !self.check(&TokenKind::Eof) {
                vars.push(self.expect_ident("Expected structured binding variable")?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RBracket, "Expected ']' in structured binding")?;
            self.expect(&TokenKind::Eq, "Expected '=' in structured binding")?;
            let init = self.parse_expr()?;
            return Ok(vec![Stmt::StructuredBind { vars, init }]);
        }

        let base_ty = self.parse_type()?;

        // Pointer-to-member local variable: `int (Base::*f1)(int) const = &Base::apply;`
        if self.check(&TokenKind::LParen)
            && matches!(self.peek_at(1), TokenKind::Ident(_))
            && matches!(self.peek_at(2), TokenKind::ColonColon)
        {
            let (mfn_ty, mfn_name) = self.parse_member_fn_ptr_tail(base_ty)?;
            let init = if self.eat(&TokenKind::Eq) {
                Some(self.parse_expr()?)
            } else {
                None
            };
            return Ok(vec![Stmt::VarDecl {
                name: mfn_name,
                ty: mfn_ty,
                mutable: false,
                init,
            }]);
        }

        if matches!(&base_ty, Type::Named(n) if n == "lock_guard" || n == "unique_lock") {
            let var = self.expect_ident("Expected lock variable name")?;
            let args = self.parse_paren_args()?;
            let mutex = match args.first() {
                Some(Expr::Ident(m)) => m.clone(),
                _ => "mtx".to_string(),
            };
            return Ok(vec![Stmt::LockGuard { var, mutex }]);
        }

        let mut decls = Vec::new();

        loop {
            let name = self.expect_ident("Expected variable name")?;
            let mut var_ty = base_ty.clone();

            let is_array = if self.eat(&TokenKind::LBracket) {
                let mut len = None;
                if let TokenKind::IntLit(n) = self.peek_kind().clone() {
                    self.advance();
                    len = Some(n as usize);
                }
                while !self.check(&TokenKind::RBracket) && !self.check(&TokenKind::Eof) {
                    self.advance();
                }
                self.expect(&TokenKind::RBracket, "Expected ']'")?;
                var_ty = Type::Array(Box::new(base_ty.clone()), len);
                true
            } else {
                false
            };

            let init = if self.check(&TokenKind::LParen) {
                let args = self.parse_paren_args()?;
                match &var_ty {
                    Type::Vec(_) => {
                        if args.len() == 2 {
                            Some(Expr::VecLit {
                                elements: Vec::new(),
                                repeat: Some((Box::new(args[1].clone()), Box::new(args[0].clone()))),
                            })
                        } else if args.len() == 1 {
                            Some(Expr::VecLit {
                                elements: Vec::new(),
                                repeat: Some((Box::new(Expr::IntLit(0)), Box::new(args[0].clone()))),
                            })
                        } else {
                            Some(Expr::VecLit {
                                elements: Vec::new(),
                                repeat: None,
                            })
                        }
                    }
                    Type::Atomic(_) => args.into_iter().next(),
                    Type::Thread => {
                        if args.len() == 1 {
                            let first = args.into_iter().next().unwrap();
                            match first {
                                Expr::Lambda { .. } => Some(first),
                                other => Some(Expr::Lambda {
                                    default_capture: CaptureDefault::ByValue,
                                    captures: Vec::new(),
                                    params: Vec::new(),
                                    return_type: Type::Void,
                                    is_mutable: false,
                                    body: vec![Stmt::ExprStmt(Expr::Call {
                                        func: Box::new(other),
                                        args: Vec::new(),
                                    })],
                                }),
                            }
                        } else if args.len() > 1 {
                            let mut it = args.into_iter();
                            let fn_expr = it.next().unwrap();
                            let call_args: Vec<Expr> = it.collect();
                            Some(Expr::Lambda {
                                default_capture: CaptureDefault::ByValue,
                                captures: Vec::new(),
                                params: Vec::new(),
                                return_type: Type::Void,
                                is_mutable: false,
                                body: vec![Stmt::ExprStmt(Expr::Call {
                                    func: Box::new(fn_expr),
                                    args: call_args,
                                })],
                            })
                        } else {
                            None
                        }
                    }
                    Type::Named(tname) => Some(Expr::StaticCall {
                        ty: tname.clone(),
                        method: "new".to_string(),
                        args,
                    }),
                    Type::GenericNamed(tname, _) => Some(Expr::StaticCall {
                        ty: tname.clone(),
                        method: "new".to_string(),
                        args,
                    }),
                    _ => args.into_iter().next(),
                }
            } else if self.check(&TokenKind::LBrace) {
                let elems = self.parse_brace_list()?;
                match &var_ty {
                    Type::Vec(_) | Type::Array(_, _) | Type::BTreeSet(_) | Type::HashSet(_) => {
                        Some(Expr::VecLit {
                            elements: elems,
                            repeat: None,
                        })
                    }
                    Type::Named(tname) | Type::GenericNamed(tname, _) => Some(Expr::StaticCall {
                        ty: tname.clone(),
                        method: "new".to_string(),
                        args: elems,
                    }),
                    _ => elems.into_iter().next(),
                }
            } else if self.eat(&TokenKind::Eq) {
                if self.check(&TokenKind::LBrace) {
                    let elems = self.parse_brace_list()?;
                    if is_array {
                        if let Type::Array(_, ref mut opt_len) = var_ty {
                            if opt_len.is_none() {
                                *opt_len = Some(elems.len());
                            }
                        }
                    }
                    match &var_ty {
                        Type::Vec(_) | Type::Array(_, _) | Type::BTreeSet(_) | Type::HashSet(_) => {
                            Some(Expr::VecLit {
                                elements: elems,
                                repeat: None,
                            })
                        }
                        Type::Named(tname) | Type::GenericNamed(tname, _) => Some(Expr::StaticCall {
                            ty: tname.clone(),
                            method: "new".to_string(),
                            args: elems,
                        }),
                        _ => Some(Expr::VecLit {
                            elements: elems,
                            repeat: None,
                        }),
                    }
                } else {
                    Some(self.parse_expr()?)
                }
            } else if let Type::Named(tname) = &var_ty {
                Some(Expr::StaticCall {
                    ty: tname.clone(),
                    method: "new".to_string(),
                    args: Vec::new(),
                })
            } else {
                None
            };

            if is_static_local {
                decls.push(Stmt::StaticLocal {
                    name,
                    ty: var_ty,
                    init: init.unwrap_or(Expr::IntLit(0)),
                });
            } else {
                decls.push(Stmt::VarDecl {
                    name,
                    ty: var_ty,
                    mutable: false,
                    init,
                });
            }

            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }

        Ok(decls)
    }

    fn parse_brace_list(&mut self) -> Result<Vec<Expr>, TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{'")?;
        let mut elems = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.check(&TokenKind::LBrace) {
                let nested = self.parse_brace_list()?;
                elems.push(Expr::VecLit {
                    elements: nested,
                    repeat: None,
                });
            } else {
                elems.push(self.parse_expr()?);
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}'")?;
        Ok(elems)
    }

    fn is_cout_stmt(&self) -> bool {
        match self.peek_kind() {
            TokenKind::Ident(s) if s == "cout" => true,
            TokenKind::Ident(s) if s == "std" => {
                matches!(self.peek_at(1), TokenKind::ColonColon)
                    && matches!(self.peek_at(2), TokenKind::Ident(c) if c == "cout")
            }
            _ => false,
        }
    }

    fn parse_cout_stmt(&mut self) -> Result<Stmt, TranspileError> {
        if matches!(self.peek_kind(), TokenKind::Ident(s) if s == "std") {
            self.advance();
            self.expect(&TokenKind::ColonColon, "Expected '::'")?;
        }
        self.advance(); // cout

        let mut args = Vec::new();
        let mut newline = false;
        let mut precision: Option<usize> = None;
        let mut hex_mode = false;
        let mut fmt_parts = Vec::new();

        while self.eat(&TokenKind::Shl) {
            if self.is_std_ident("endl") {
                self.consume_std_ident();
                newline = true;
                continue;
            }
            if self.is_std_ident("hex") {
                self.consume_std_ident();
                hex_mode = true;
                continue;
            }
            if self.is_std_ident("dec") {
                self.consume_std_ident();
                hex_mode = false;
                continue;
            }
            if self.is_std_ident("fixed")
                || self.is_std_ident("boolalpha")
                || self.is_std_ident("defaultfloat")
            {
                self.consume_std_ident();
                continue;
            }
            if self.is_std_ident("setprecision") {
                self.consume_std_ident();
                let pargs = self.parse_paren_args()?;
                if let Some(Expr::IntLit(n)) = pargs.first() {
                    precision = Some(*n as usize);
                }
                continue;
            }

            let expr = self.parse_shift_operand()?;
            if let Expr::StringLit(ref s) = expr {
                if s == "\n" {
                    newline = true;
                    continue;
                }
                if s.ends_with('\n') && s.len() > 1 {
                    let trimmed = s[..s.len() - 1].to_string();
                    newline = true;
                    fmt_parts.push(trimmed.replace('{', "{{").replace('}', "}}"));
                    continue;
                }
                fmt_parts.push(s.replace('{', "{{").replace('}', "}}"));
            } else if let Expr::CharLit('\n') = expr {
                newline = true;
            } else {
                if hex_mode {
                    fmt_parts.push("{:x}".to_string());
                } else if let Some(p) = precision {
                    fmt_parts.push(format!("{{:.{}}}", p));
                } else {
                    fmt_parts.push("{}".to_string());
                }
                args.push(expr);
            }
        }
        self.expect(&TokenKind::Semi, "Expected ';' after cout")?;

        let format = if args.is_empty() && fmt_parts.is_empty() {
            None
        } else {
            Some(fmt_parts.concat())
        };
        Ok(Stmt::Print {
            newline,
            format,
            args,
        })
    }

    fn is_std_ident(&self, target: &str) -> bool {
        match self.peek_kind() {
            TokenKind::Ident(s) if s == target => true,
            TokenKind::Ident(s) if s == "std" => {
                matches!(self.peek_at(1), TokenKind::ColonColon)
                    && matches!(self.peek_at(2), TokenKind::Ident(n) if n == target)
            }
            _ => false,
        }
    }

    fn consume_std_ident(&mut self) {
        if matches!(self.peek_kind(), TokenKind::Ident(s) if s == "std") {
            self.advance();
            self.advance();
        }
        self.advance();
    }

    fn parse_shift_operand(&mut self) -> Result<Expr, TranspileError> {
        self.parse_add()
    }

    fn parse_if(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwIf, "Expected 'if'")?;
        self.expect(&TokenKind::LParen, "Expected '(' after if")?;

        if self.is_type_start() {
            let _ty = self.parse_type()?;
            let var = self.expect_ident("Expected variable in if-init")?;
            self.expect(&TokenKind::Eq, "Expected '=' in if-init")?;
            let init_expr = self.parse_expr()?;
            self.expect(&TokenKind::RParen, "Expected ')' after if-init")?;
            let body = if self.check(&TokenKind::LBrace) {
                self.parse_block()?
            } else {
                vec![self.parse_stmt()?]
            };
            if let Expr::DynamicCast { target_type, expr } = init_expr {
                return Ok(Stmt::IfLetDowncast {
                    var,
                    target_type,
                    expr: *expr,
                    body,
                });
            }
            return Ok(Stmt::If {
                cond: init_expr,
                then_branch: body,
                else_branch: None,
            });
        }

        let cond = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "Expected ')' after if condition")?;
        let then_branch = if self.check(&TokenKind::LBrace) {
            self.parse_block()?
        } else {
            vec![self.parse_stmt()?]
        };
        let else_branch = if self.eat(&TokenKind::KwElse) {
            if self.check(&TokenKind::KwIf) {
                Some(vec![self.parse_if()?])
            } else if self.check(&TokenKind::LBrace) {
                Some(self.parse_block()?)
            } else {
                Some(vec![self.parse_stmt()?])
            }
        } else {
            None
        };
        Ok(Stmt::If {
            cond,
            then_branch,
            else_branch,
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwWhile, "Expected 'while'")?;
        self.expect(&TokenKind::LParen, "Expected '(' after while")?;
        let cond = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "Expected ')' after while condition")?;
        let body = if self.check(&TokenKind::LBrace) {
            self.parse_block()?
        } else {
            vec![self.parse_stmt()?]
        };
        Ok(Stmt::While { cond, body })
    }

    fn parse_for(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwFor, "Expected 'for'")?;
        self.expect(&TokenKind::LParen, "Expected '(' after for")?;

        if self.looks_like_range_for() {
            let ty = self.parse_type()?;
            // Structured binding range-for: `for (const auto& [k, v] : map)`
            if self.eat(&TokenKind::LBracket) {
                let k_var = self.expect_ident("Expected key variable")?;
                self.expect(&TokenKind::Comma, "Expected ','")?;
                let v_var = self.expect_ident("Expected value variable")?;
                self.expect(&TokenKind::RBracket, "Expected ']'")?;
                self.expect(&TokenKind::Colon, "Expected ':' in range-for")?;
                let iterable = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "Expected ')' after range-for")?;
                let body = if self.check(&TokenKind::LBrace) {
                    self.parse_block()?
                } else {
                    vec![self.parse_stmt()?]
                };
                return Ok(Stmt::ForEachKV {
                    k_var,
                    v_var,
                    iterable,
                    body,
                });
            }
            let var = self.expect_ident("Expected range-for variable")?;
            self.expect(&TokenKind::Colon, "Expected ':' in range-for")?;
            let iterable = self.parse_expr()?;
            self.expect(&TokenKind::RParen, "Expected ')' after range-for")?;
            let body = if self.check(&TokenKind::LBrace) {
                self.parse_block()?
            } else {
                vec![self.parse_stmt()?]
            };
            let (by_ref, by_mut_ref) = match ty {
                Type::Ref { mutable, .. } => (!mutable, mutable),
                _ => (false, false),
            };
            return Ok(Stmt::ForEach {
                var,
                by_ref,
                by_mut_ref,
                iterable,
                body,
            });
        }

        let init = if self.eat(&TokenKind::Semi) {
            None
        } else if self.is_type_start() {
            let mut decls = self.parse_var_decls()?;
            self.expect(&TokenKind::Semi, "Expected ';' after for init")?;
            Some(Box::new(decls.remove(0)))
        } else {
            let s = self.parse_expr_stmt_inner()?;
            self.expect(&TokenKind::Semi, "Expected ';' after for init")?;
            Some(Box::new(s))
        };

        let cond = if self.eat(&TokenKind::Semi) {
            None
        } else {
            let c = self.parse_expr()?;
            self.expect(&TokenKind::Semi, "Expected ';' after for cond")?;
            Some(c)
        };

        let step = if self.check(&TokenKind::RParen) {
            None
        } else {
            Some(Box::new(self.parse_expr_stmt_inner()?))
        };
        self.expect(&TokenKind::RParen, "Expected ')' after for clauses")?;
        let body = if self.check(&TokenKind::LBrace) {
            self.parse_block()?
        } else {
            vec![self.parse_stmt()?]
        };

        Ok(Stmt::ForCStyle {
            init,
            cond,
            step,
            body,
        })
    }

    fn looks_like_range_for(&self) -> bool {
        let mut idx = self.pos;
        let mut depth = 0usize;
        while let Some(tok) = self.tokens.get(idx) {
            match tok.kind {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                }
                TokenKind::Semi if depth == 0 => return false,
                TokenKind::Colon if depth == 0 => return true,
                TokenKind::Eof => return false,
                _ => {}
            }
            idx += 1;
        }
        false
    }

    fn parse_switch(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwSwitch, "Expected 'switch'")?;
        self.expect(&TokenKind::LParen, "Expected '(' after switch")?;
        let expr = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "Expected ')' after switch expr")?;
        self.expect(&TokenKind::LBrace, "Expected '{' in switch")?;

        if self.looks_like_duff_device() {
            return self.parse_duff_switch(expr);
        }

        let mut arms = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let mut pats = Vec::new();
            let mut is_default = false;
            loop {
                if self.eat(&TokenKind::KwCase) {
                    let pat = self.parse_case_pattern()?;
                    self.expect(&TokenKind::Colon, "Expected ':' after case")?;
                    pats.push(pat);
                } else if self.eat(&TokenKind::KwDefault) {
                    self.expect(&TokenKind::Colon, "Expected ':' after default")?;
                    is_default = true;
                } else {
                    break;
                }
            }
            if pats.is_empty() && !is_default {
                return Err(self.err("Expected 'case' or 'default' in switch"));
            }

            let pattern = if is_default {
                Pattern::Wildcard
            } else if pats.len() == 1 {
                pats.remove(0)
            } else {
                Pattern::Or(pats)
            };

            let mut body = Vec::new();
            while !self.check(&TokenKind::KwCase)
                && !self.check(&TokenKind::KwDefault)
                && !self.check(&TokenKind::RBrace)
                && !self.check(&TokenKind::Eof)
            {
                if self.eat(&TokenKind::KwBreak) {
                    let _ = self.eat(&TokenKind::Semi);
                    break;
                }
                body.push(self.parse_stmt()?);
            }
            arms.push(MatchArm {
                pattern,
                guard: None,
                body,
            });
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after switch")?;
        Ok(Stmt::Match { expr, arms })
    }

    fn looks_like_duff_device(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::KwCase)
            && matches!(self.peek_at(2), TokenKind::Colon)
            && matches!(self.peek_at(3), TokenKind::KwDo)
            && matches!(self.peek_at(4), TokenKind::LBrace)
    }

    fn parse_duff_switch(&mut self, expr: Expr) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwCase, "Expected 'case' in Duff's Device")?;
        let first_val = match self.peek_kind().clone() {
            TokenKind::IntLit(n) => {
                self.advance();
                n
            }
            _ => return Err(self.err("Expected integer case label in Duff's Device")),
        };
        self.expect(&TokenKind::Colon, "Expected ':'")?;
        self.expect(&TokenKind::KwDo, "Expected 'do'")?;
        self.expect(&TokenKind::LBrace, "Expected '{'")?;

        let mut cases: Vec<(i64, Vec<Stmt>)> = vec![(first_val, Vec::new())];
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::KwCase) {
                let cval = match self.peek_kind().clone() {
                    TokenKind::IntLit(n) => {
                        self.advance();
                        n
                    }
                    _ => return Err(self.err("Expected integer case label")),
                };
                self.expect(&TokenKind::Colon, "Expected ':' after case label")?;
                cases.push((cval, Vec::new()));
            } else {
                let st = self.parse_stmt()?;
                cases.last_mut().unwrap().1.push(st);
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' closing do in Duff's Device")?;
        self.expect(&TokenKind::KwWhile, "Expected 'while' in Duff's Device")?;
        self.expect(&TokenKind::LParen, "Expected '('")?;
        let while_cond = self.parse_expr()?;
        self.expect(&TokenKind::RParen, "Expected ')'")?;
        self.expect(&TokenKind::Semi, "Expected ';'")?;
        self.expect(&TokenKind::RBrace, "Expected '}' closing switch")?;

        Ok(Stmt::DuffSwitch {
            expr,
            cases,
            while_cond,
        })
    }

    fn parse_case_pattern(&mut self) -> Result<Pattern, TranspileError> {
        let neg = self.eat(&TokenKind::Minus);
        match self.peek_kind().clone() {
            TokenKind::IntLit(n) => {
                self.advance();
                Ok(Pattern::IntLit(if neg { -n } else { n }))
            }
            TokenKind::CharLit(c) => {
                self.advance();
                Ok(Pattern::CharLit(c))
            }
            TokenKind::Ident(first) => {
                self.advance();
                if self.eat(&TokenKind::ColonColon) {
                    let variant = self.expect_ident("Expected enum variant in case")?;
                    Ok(Pattern::EnumVariant {
                        enum_name: Some(first),
                        variant,
                        bindings: Vec::new(),
                    })
                } else {
                    Ok(Pattern::EnumVariant {
                        enum_name: None,
                        variant: first,
                        bindings: Vec::new(),
                    })
                }
            }
            _ => Err(self.err("Unsupported switch case literal")),
        }
    }

    fn parse_expr_stmt_inner(&mut self) -> Result<Stmt, TranspileError> {
        let lhs = self.parse_expr()?;
        // Stream write statement: `oss << "a" << 1;`
        if self.check(&TokenKind::Shl) {
            let mut items = Vec::new();
            while self.eat(&TokenKind::Shl) {
                items.push(self.parse_add()?);
            }
            return Ok(Stmt::ExprStmt(Expr::StreamWrite {
                stream: Box::new(lhs),
                items,
            }));
        }
        if let Expr::ArrowCall {
            ref receiver,
            ref method,
            ..
        } = lhs
        {
            if method.starts_with('~') {
                return Ok(Stmt::DropInPlace((**receiver).clone()));
            }
        }
        let op = match self.peek_kind() {
            TokenKind::Eq => Some(AssignOp::Assign),
            TokenKind::PlusEq => Some(AssignOp::AddAssign),
            TokenKind::MinusEq => Some(AssignOp::SubAssign),
            TokenKind::StarEq => Some(AssignOp::MulAssign),
            TokenKind::SlashEq => Some(AssignOp::DivAssign),
            TokenKind::PercentEq => Some(AssignOp::ModAssign),
            TokenKind::AmpEq => Some(AssignOp::BitAndAssign),
            TokenKind::PipeEq => Some(AssignOp::BitOrAssign),
            TokenKind::CaretEq => Some(AssignOp::BitXorAssign),
            TokenKind::ShlEq => Some(AssignOp::ShlAssign),
            TokenKind::ShrEq => Some(AssignOp::ShrAssign),
            _ => None,
        };
        if let Some(assign_op) = op {
            self.advance();
            let rhs = self.parse_expr()?;
            Ok(Stmt::Assign {
                target: lhs,
                op: assign_op,
                value: rhs,
            })
        } else {
            if let Expr::Call { ref func, ref args } = lhs {
                if let Expr::Ident(ref mname) = **func {
                    match (mname.as_str(), args.len()) {
                        ("EXPECT_EQ" | "ASSERT_EQ", 2) => {
                            return Ok(Stmt::AssertEq {
                                left: args[0].clone(),
                                right: args[1].clone(),
                            });
                        }
                        ("EXPECT_NE" | "ASSERT_NE", 2) => {
                            return Ok(Stmt::AssertNe {
                                left: args[0].clone(),
                                right: args[1].clone(),
                            });
                        }
                        ("EXPECT_TRUE" | "ASSERT_TRUE" | "REQUIRE" | "CHECK", 1) => {
                            return Ok(Stmt::Assert {
                                cond: args[0].clone(),
                            });
                        }
                        ("EXPECT_FALSE" | "ASSERT_FALSE" | "REQUIRE_FALSE", 1) => {
                            return Ok(Stmt::Assert {
                                cond: Expr::Unary {
                                    op: UnaryOp::Not,
                                    operand: Box::new(args[0].clone()),
                                },
                            });
                        }
                        _ => {}
                    }
                }
            }
            Ok(Stmt::ExprStmt(lhs))
        }
    }

    fn parse_paren_args(&mut self) -> Result<Vec<Expr>, TranspileError> {
        self.expect(&TokenKind::LParen, "Expected '('")?;
        let mut args = Vec::new();
        while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
            args.push(self.parse_expr()?);
            let _ = self.eat(&TokenKind::Ellipsis);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "Expected ')'")?;
        Ok(args)
    }

    pub fn parse_expr(&mut self) -> Result<Expr, TranspileError> {
        self.parse_ternary()
    }

    fn parse_ternary(&mut self) -> Result<Expr, TranspileError> {
        let cond = self.parse_or()?;
        if self.eat(&TokenKind::Question) {
            let then_expr = self.parse_expr()?;
            self.expect(&TokenKind::Colon, "Expected ':' in ternary expression")?;
            let else_expr = self.parse_ternary()?;
            Ok(Expr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            })
        } else {
            Ok(cond)
        }
    }

    fn parse_or(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_and()?;
        while self.eat(&TokenKind::OrOr) {
            let right = self.parse_and()?;
            left = Expr::Binary {
                op: BinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_bitor()?;
        while self.eat(&TokenKind::AndAnd) {
            let right = self.parse_bitor()?;
            left = Expr::Binary {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_bitor(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_bitxor()?;
        while self.eat(&TokenKind::Pipe) {
            let right = self.parse_bitxor()?;
            left = Expr::Binary {
                op: BinOp::BitOr,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_bitxor(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_bitand()?;
        while self.eat(&TokenKind::Caret) {
            let right = self.parse_bitand()?;
            left = Expr::Binary {
                op: BinOp::BitXor,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_bitand(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_eq()?;
        while self.eat(&TokenKind::Amp) {
            let right = self.parse_eq()?;
            left = Expr::Binary {
                op: BinOp::BitAnd,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_eq(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_rel()?;
        loop {
            let op = if self.eat(&TokenKind::EqEq) {
                BinOp::Eq
            } else if self.eat(&TokenKind::NotEq) {
                BinOp::Ne
            } else {
                break;
            };
            let right = self.parse_rel()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_rel(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_shift()?;
        loop {
            let op = if self.eat(&TokenKind::Lt) {
                BinOp::Lt
            } else if self.eat(&TokenKind::Le) {
                BinOp::Le
            } else if self.eat(&TokenKind::Gt) {
                BinOp::Gt
            } else if self.eat(&TokenKind::Ge) {
                BinOp::Ge
            } else {
                break;
            };
            let right = self.parse_shift()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_add()?;
        loop {
            let op = if self.eat(&TokenKind::Shl) {
                BinOp::Shl
            } else if self.eat(&TokenKind::Shr) {
                BinOp::Shr
            } else {
                break;
            };
            let right = self.parse_add()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_mul()?;
        loop {
            let op = if self.eat(&TokenKind::Plus) {
                BinOp::Add
            } else if self.eat(&TokenKind::Minus) {
                BinOp::Sub
            } else {
                break;
            };
            let right = self.parse_mul()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, TranspileError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.eat(&TokenKind::Star) {
                BinOp::Mul
            } else if self.eat(&TokenKind::Slash) {
                BinOp::Div
            } else if self.eat(&TokenKind::Percent) {
                BinOp::Mod
            } else {
                break;
            };
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, TranspileError> {
        if self.eat(&TokenKind::Minus) {
            let operand = self.parse_unary()?;
            return Ok(Expr::Unary {
                op: UnaryOp::Neg,
                operand: Box::new(operand),
            });
        }
        if self.eat(&TokenKind::Bang) {
            let operand = self.parse_unary()?;
            return Ok(Expr::Unary {
                op: UnaryOp::Not,
                operand: Box::new(operand),
            });
        }
        if self.eat(&TokenKind::PlusPlus) {
            let target = self.parse_unary()?;
            return Ok(Expr::IncDec {
                target: Box::new(target),
                is_inc: true,
                is_prefix: true,
            });
        }
        if self.eat(&TokenKind::MinusMinus) {
            let target = self.parse_unary()?;
            return Ok(Expr::IncDec {
                target: Box::new(target),
                is_inc: false,
                is_prefix: true,
            });
        }
        if self.eat(&TokenKind::Amp) {
            // Pointer-to-member expression: `&Base::apply`
            if matches!(self.peek_kind(), TokenKind::Ident(_))
                && matches!(self.peek_at(1), TokenKind::ColonColon)
            {
                let cname = self.expect_ident("Expected class name")?;
                self.advance(); // ::
                let mname = self.expect_ident("Expected member name")?;
                return Ok(Expr::MemberPtr {
                    class_name: cname,
                    member: mname,
                });
            }
            let operand = self.parse_unary()?;
            return Ok(Expr::AddrOf(Box::new(operand)));
        }
        if self.eat(&TokenKind::Star) {
            let operand = self.parse_unary()?;
            return Ok(Expr::Unary {
                op: UnaryOp::Deref,
                operand: Box::new(operand),
            });
        }
        if self.eat(&TokenKind::KwNew) {
            let placement = if self.eat(&TokenKind::LParen) {
                let buf = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "Expected ')' after placement new buffer")?;
                Some(Box::new(buf))
            } else {
                None
            };
            let ty = self.expect_ident("Expected type after new")?;
            let args = if self.check(&TokenKind::LParen) {
                self.parse_paren_args()?
            } else {
                Vec::new()
            };
            return Ok(Expr::New {
                ty,
                args,
                placement,
            });
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, TranspileError> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.eat(&TokenKind::Dot) {
                let member = self.expect_ident("Expected member name after '.'")?;
                if self.check(&TokenKind::LParen) {
                    let args = self.parse_paren_args()?;
                    expr = Expr::MethodCall {
                        receiver: Box::new(expr),
                        method: member,
                        args,
                    };
                } else {
                    expr = Expr::FieldAccess {
                        object: Box::new(expr),
                        field: member,
                    };
                }
            } else if self.eat(&TokenKind::ArrowStar) {
                let member_fn = self.parse_primary()?;
                let args = if self.check(&TokenKind::LParen) {
                    self.parse_paren_args()?
                } else {
                    Vec::new()
                };
                expr = Expr::ArrowMemberCall {
                    object: Box::new(expr),
                    member_fn: Box::new(member_fn),
                    args,
                };
            } else if self.eat(&TokenKind::Arrow) {
                let is_dtor = self.eat(&TokenKind::Tilde);
                let mut member = self.expect_ident("Expected member name after '->'")?;
                if is_dtor {
                    member = format!("~{}", member);
                }
                if self.check(&TokenKind::LParen) {
                    let args = self.parse_paren_args()?;
                    expr = Expr::ArrowCall {
                        receiver: Box::new(expr),
                        method: member,
                        args,
                    };
                } else {
                    expr = Expr::ArrowAccess {
                        object: Box::new(expr),
                        field: member,
                    };
                }
            } else if self.eat(&TokenKind::LBracket) {
                let index = self.parse_expr()?;
                self.expect(&TokenKind::RBracket, "Expected ']'")?;
                expr = Expr::Index {
                    object: Box::new(expr),
                    index: Box::new(index),
                };
            } else if self.eat(&TokenKind::PlusPlus) {
                expr = Expr::IncDec {
                    target: Box::new(expr),
                    is_inc: true,
                    is_prefix: false,
                };
            } else if self.eat(&TokenKind::MinusMinus) {
                expr = Expr::IncDec {
                    target: Box::new(expr),
                    is_inc: false,
                    is_prefix: false,
                };
            } else if self.check(&TokenKind::LParen) {
                let args = self.parse_paren_args()?;
                if let Expr::ArrowMemberCall {
                    object,
                    member_fn,
                    args: prev_args,
                } = expr
                {
                    let mut all_args = prev_args;
                    all_args.extend(args);
                    expr = Expr::ArrowMemberCall {
                        object,
                        member_fn,
                        args: all_args,
                    };
                } else {
                    expr = Expr::Call {
                        func: Box::new(expr),
                        args,
                    };
                }
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_lambda(&mut self) -> Result<Expr, TranspileError> {
        self.expect(&TokenKind::LBracket, "Expected '[' starting lambda")?;
        let mut default_capture = CaptureDefault::None;
        let mut captures = Vec::new();
        while !self.check(&TokenKind::RBracket) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Eq) {
                default_capture = CaptureDefault::ByValue;
            } else if self.eat(&TokenKind::Amp) {
                if matches!(self.peek_kind(), TokenKind::Ident(_)) {
                    let name = self.expect_ident("Expected capture name")?;
                    captures.push(LambdaCapture { name, by_ref: true });
                } else {
                    default_capture = CaptureDefault::ByRef;
                }
            } else if matches!(self.peek_kind(), TokenKind::Ident(_)) {
                let name = self.expect_ident("Expected capture name")?;
                captures.push(LambdaCapture {
                    name,
                    by_ref: false,
                });
            } else {
                self.advance();
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBracket, "Expected ']' after lambda captures")?;

        let params = if self.check(&TokenKind::LParen) {
            self.parse_params()?.0
        } else {
            Vec::new()
        };
        let is_mutable = self.eat(&TokenKind::KwMutable);
        let return_type = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            Type::Auto
        };
        let body = self.parse_block()?;
        Ok(Expr::Lambda {
            default_capture,
            captures,
            params,
            return_type,
            is_mutable,
            body,
        })
    }

    fn parse_primary(&mut self) -> Result<Expr, TranspileError> {
        match self.peek_kind().clone() {
            TokenKind::IntLit(n) => {
                self.advance();
                Ok(Expr::IntLit(n))
            }
            TokenKind::FloatLit(f) => {
                self.advance();
                Ok(Expr::FloatLit(f))
            }
            TokenKind::KwTrue => {
                self.advance();
                Ok(Expr::BoolLit(true))
            }
            TokenKind::KwFalse => {
                self.advance();
                Ok(Expr::BoolLit(false))
            }
            TokenKind::CharLit(c) => {
                self.advance();
                Ok(Expr::CharLit(c))
            }
            TokenKind::StringLit(s) => {
                self.advance();
                Ok(Expr::StringLit(s))
            }
            TokenKind::KwThis => {
                self.advance();
                Ok(Expr::SelfRef)
            }
            TokenKind::KwNullptr => {
                self.advance();
                Ok(Expr::NullPtr)
            }
            TokenKind::LBracket => self.parse_lambda(),
            TokenKind::KwVaArg => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after va_arg")?;
                let _list = self.parse_expr()?;
                self.expect(&TokenKind::Comma, "Expected ',' in va_arg")?;
                let ty = self.parse_type()?;
                self.expect(&TokenKind::RParen, "Expected ')' after va_arg")?;
                Ok(Expr::VaArg(ty))
            }
            TokenKind::KwSizeof => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after sizeof")?;
                let ty = self.parse_type()?;
                self.expect(&TokenKind::RParen, "Expected ')' after sizeof")?;
                Ok(Expr::SizeOf(ty))
            }
            TokenKind::KwStaticCast => {
                self.advance();
                self.expect(&TokenKind::Lt, "Expected '<' in static_cast")?;
                let ty = self.parse_type()?;
                if self.check(&TokenKind::Shr) {
                    self.tokens[self.pos].kind = TokenKind::Gt;
                } else {
                    self.expect(&TokenKind::Gt, "Expected '>' in static_cast")?;
                }
                self.expect(&TokenKind::LParen, "Expected '(' in static_cast")?;
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "Expected ')' in static_cast")?;
                Ok(Expr::Cast {
                    expr: Box::new(expr),
                    ty,
                })
            }
            TokenKind::KwDynamicCast => {
                self.advance();
                self.expect(&TokenKind::Lt, "Expected '<' in dynamic_cast")?;
                let ty = self.parse_type()?;
                self.expect(&TokenKind::Gt, "Expected '>' in dynamic_cast")?;
                self.expect(&TokenKind::LParen, "Expected '(' in dynamic_cast")?;
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "Expected ')' in dynamic_cast")?;
                let target_type = match ty {
                    Type::RawPtr { inner, .. } => match *inner {
                        Type::Named(n) => n,
                        _ => "Unknown".to_string(),
                    },
                    Type::Named(n) => n,
                    _ => "Unknown".to_string(),
                };
                Ok(Expr::DynamicCast {
                    target_type,
                    expr: Box::new(expr),
                })
            }
            TokenKind::LParen => {
                self.advance();
                let mut inner = self.parse_expr()?;
                // Handle `(obj->*fn)(val)` immediately inside/after parens
                if self.eat(&TokenKind::ArrowStar) {
                    let member_fn = self.parse_primary()?;
                    self.expect(&TokenKind::RParen, "Expected ')' after member pointer call")?;
                    let args = self.parse_paren_args()?;
                    return Ok(Expr::ArrowMemberCall {
                        object: Box::new(inner),
                        member_fn: Box::new(member_fn),
                        args,
                    });
                }
                // Handle comma operator `(a, b)`
                while self.eat(&TokenKind::Comma) {
                    let rhs = self.parse_expr()?;
                    inner = Expr::Comma(Box::new(inner), Box::new(rhs));
                }
                self.expect(&TokenKind::RParen, "Expected ')'")?;
                Ok(inner)
            }
            TokenKind::LBrace => {
                let elems = self.parse_brace_list()?;
                Ok(Expr::VecLit {
                    elements: elems,
                    repeat: None,
                })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if self.check(&TokenKind::ColonColon) {
                    let mut segs = vec![name];
                    while self.eat(&TokenKind::ColonColon) {
                        segs.push(self.expect_ident("Expected identifier after '::'")?);
                    }
                    if segs[0] == "std" && segs.len() == 2 {
                        let sub = &segs[1];
                        if sub == "nullopt" {
                            return Ok(Expr::NoneExpr);
                        }
                        if sub == "move" {
                            let args = self.parse_paren_args()?;
                            let inner = args.into_iter().next().unwrap_or(Expr::IntLit(0));
                            return Ok(Expr::Move(Box::new(inner)));
                        }
                        if sub == "make_optional" {
                            let args = self.parse_paren_args()?;
                            let inner = args.into_iter().next().unwrap_or(Expr::IntLit(0));
                            return Ok(Expr::SomeExpr(Box::new(inner)));
                        }
                        if sub == "make_pair" || sub == "make_tuple" {
                            let args = self.parse_paren_args()?;
                            return Ok(Expr::TupleLit(args));
                        }
                        if sub == "get" && self.eat(&TokenKind::Lt) {
                            if let TokenKind::IntLit(idx) = self.peek_kind().clone() {
                                self.advance();
                                self.expect(&TokenKind::Gt, "Expected '>' in std::get")?;
                                let args = self.parse_paren_args()?;
                                let tup = args.into_iter().next().unwrap_or(Expr::IntLit(0));
                                return Ok(Expr::TupleGet {
                                    index: idx as usize,
                                    tuple: Box::new(tup),
                                });
                            }
                            let gty = self.parse_type()?;
                            if self.check(&TokenKind::Shr) {
                                self.tokens[self.pos].kind = TokenKind::Gt;
                            } else {
                                self.expect(&TokenKind::Gt, "Expected '>' in std::get")?;
                            }
                            let args = self.parse_paren_args()?;
                            let v = args.into_iter().next().unwrap_or(Expr::IntLit(0));
                            return Ok(Expr::VariantGet {
                                ty: gty,
                                variant: Box::new(v),
                            });
                        }
                        if sub == "holds_alternative" && self.eat(&TokenKind::Lt) {
                            let hty = self.parse_type()?;
                            if self.check(&TokenKind::Shr) {
                                self.tokens[self.pos].kind = TokenKind::Gt;
                            } else {
                                self.expect(&TokenKind::Gt, "Expected '>' in holds_alternative")?;
                            }
                            let args = self.parse_paren_args()?;
                            let v = args.into_iter().next().unwrap_or(Expr::IntLit(0));
                            return Ok(Expr::VariantHolds {
                                ty: hty,
                                variant: Box::new(v),
                            });
                        }
                        if (sub == "make_unique" || sub == "make_shared")
                            && self.eat(&TokenKind::Lt)
                        {
                            let targ = self.parse_type()?;
                            if self.check(&TokenKind::Shr) {
                                self.tokens[self.pos].kind = TokenKind::Gt;
                            } else {
                                self.expect(&TokenKind::Gt, "Expected '>'")?;
                            }
                            let args = self.parse_paren_args()?;
                            let tname = match targ {
                                Type::Named(n) => n,
                                _ => "Unknown".to_string(),
                            };
                            return Ok(Expr::StaticCall {
                                ty: "std".to_string(),
                                method: format!("{}_{}", sub, tname),
                                args,
                            });
                        }
                        if self.check(&TokenKind::LParen) {
                            let args = self.parse_paren_args()?;
                            return Ok(Expr::StaticCall {
                                ty: "std".to_string(),
                                method: sub.clone(),
                                args,
                            });
                        }
                        return Ok(Expr::Ident(sub.clone()));
                    }
                    let last = segs.pop().unwrap();
                    let ty = segs.pop().unwrap();
                    if self.check(&TokenKind::LParen) {
                        let args = self.parse_paren_args()?;
                        return Ok(Expr::StaticCall {
                            ty,
                            method: last,
                            args,
                        });
                    }
                    return Ok(Expr::EnumVariant {
                        enum_name: ty,
                        variant: last,
                        args: Vec::new(),
                    });
                }

                // Generic struct/function instantiation: `BoxVal<int>(...)` or `clamp_val<int>(...)`
                if self.check(&TokenKind::Lt)
                    && (self.known_types.contains(&name) || self.template_params_in_scope.contains(&name))
                {
                    let saved = self.pos;
                    self.advance(); // <
                    let mut depth = 1usize;
                    while depth > 0 && !self.check(&TokenKind::Eof) {
                        if self.eat(&TokenKind::Lt) {
                            depth += 1;
                        } else if self.eat(&TokenKind::Gt) {
                            depth -= 1;
                        } else if self.check(&TokenKind::Shr) {
                            if depth >= 2 {
                                depth -= 2;
                                self.advance();
                            } else {
                                depth = 0;
                                self.advance();
                            }
                        } else {
                            self.advance();
                        }
                    }
                    if self.check(&TokenKind::LParen) {
                        let args = self.parse_paren_args()?;
                        return Ok(Expr::StaticCall {
                            ty: name,
                            method: "new".to_string(),
                            args,
                        });
                    }
                    self.pos = saved;
                }

                if self.check(&TokenKind::LParen) && self.known_types.contains(&name) {
                    let args = self.parse_paren_args()?;
                    return Ok(Expr::StaticCall {
                        ty: name,
                        method: "new".to_string(),
                        args,
                    });
                }

                Ok(Expr::Ident(name))
            }
            _ => Err(self.err(format!(
                "Unexpected token in C++ expression: {:?}",
                self.peek_kind()
            ))),
        }
    }
}

fn default_expr_for_type(ty: &Type) -> Expr {
    match ty {
        Type::Bool => Expr::BoolLit(false),
        Type::Char => Expr::CharLit('\0'),
        Type::F32 | Type::F64 => Expr::FloatLit(0.0),
        Type::String => Expr::StringLit(String::new()),
        Type::Vec(_) => Expr::VecLit {
            elements: Vec::new(),
            repeat: None,
        },
        _ => Expr::IntLit(0),
    }
}
