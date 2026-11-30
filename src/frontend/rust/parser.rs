use crate::diagnostics::TranspileError;
use crate::frontend::rust::lexer::{Token, TokenKind};
use crate::ir::*;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn peek_next_kind(&self) -> &TokenKind {
        self.tokens
            .get(self.pos + 1)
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
                "rust-parser",
                format!("{}, found {:?}", msg, self.peek_kind()),
                Some(self.peek().span),
            ))
        }
    }

    fn expect_ident(&mut self, msg: &str) -> Result<String, TranspileError> {
        match self.peek_kind().clone() {
            TokenKind::Ident(name) => {
                self.advance();
                Ok(name)
            }
            _ => Err(TranspileError::new(
                "rust-parser",
                format!("{}, found {:?}", msg, self.peek_kind()),
                Some(self.peek().span),
            )),
        }
    }

    fn err(&self, msg: impl Into<String>) -> TranspileError {
        TranspileError::new("rust-parser", msg, Some(self.peek().span))
    }

    fn eat_visibility(&mut self) -> bool {
        if !self.eat(&TokenKind::KwPub) {
            return false;
        }
        if self.eat(&TokenKind::LParen) {
            let mut depth = 1usize;
            while depth > 0 && !self.check(&TokenKind::Eof) {
                match self.peek_kind() {
                    TokenKind::LParen => {
                        depth += 1;
                        self.advance();
                    }
                    TokenKind::RParen => {
                        depth -= 1;
                        self.advance();
                    }
                    _ => {
                        self.advance();
                    }
                }
            }
        }
        true
    }

    pub fn parse_program(&mut self) -> Result<Program, TranspileError> {
        let mut items = Vec::new();
        while !self.check(&TokenKind::Eof) {
            self.parse_top_level_item(&mut items)?;
        }
        Ok(Program { items })
    }

    fn parse_top_level_item(&mut self, items: &mut Vec<Item>) -> Result<(), TranspileError> {
        let mut is_test = false;
        let mut is_repr_c = false;
        let mut is_no_mangle = false;
        let mut is_cfg_test = false;
        while let TokenKind::Attr(attr) = self.peek_kind().clone() {
            self.advance();
            match attr.as_str() {
                "test" => is_test = true,
                "cfg(test)" => is_cfg_test = true,
                "repr(C)" => is_repr_c = true,
                "no_mangle" => is_no_mangle = true,
                _ => {}
            }
        }
        if self.check(&TokenKind::KwUse) {
            self.skip_until_semi();
            return Ok(());
        }
        let is_pub = self.eat_visibility();
        if self.check(&TokenKind::KwUse) {
            self.skip_until_semi();
            return Ok(());
        }
        let mut is_extern_c = is_no_mangle;
        if let TokenKind::Ident(s) = self.peek_kind() {
            if s == "extern" {
                self.advance();
                if matches!(self.peek_kind(), TokenKind::StringLit(_)) {
                    self.advance();
                }
                is_extern_c = true;
            }
        }
        match self.peek_kind() {
            TokenKind::KwMod => {
                self.advance();
                let _mod_name = self.expect_ident("Expected module name after 'mod'")?;
                if self.eat(&TokenKind::LBrace) {
                    let prev_len = items.len();
                    while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
                        self.parse_top_level_item(items)?;
                    }
                    self.expect(&TokenKind::RBrace, "Expected '}' closing inline mod")?;
                    if is_cfg_test {
                        for it in &mut items[prev_len..] {
                            if let Item::Function(f) = it {
                                f.test_suite = f.test_suite.take().or_else(|| Some("tests".to_string()));
                            }
                        }
                    }
                } else {
                    self.expect(&TokenKind::Semi, "Expected ';' or '{' after mod name")?;
                }
            }
            TokenKind::KwConst => items.push(Item::Const(self.parse_const()?)),
            TokenKind::KwType => items.push(self.parse_type_alias()?),
            TokenKind::KwStruct => {
                let mut s = self.parse_struct()?;
                s.is_repr_c = is_repr_c;
                items.push(Item::Struct(s));
            }
            TokenKind::KwEnum => {
                let mut e = self.parse_enum()?;
                e.is_repr_c = is_repr_c;
                items.push(Item::Enum(e));
            }
            TokenKind::KwImpl => items.push(Item::Impl(self.parse_impl()?)),
            TokenKind::KwFn => {
                let mut f = self.parse_function(is_pub)?;
                f.is_test = is_test;
                f.is_extern = is_extern_c;
                items.push(Item::Function(f));
            }
            TokenKind::Ident(s) if s == "static" => {
                self.advance();
                let _is_mut = self.eat(&TokenKind::KwMut);
                let name = self.expect_ident("Expected static variable name")?;
                self.expect(&TokenKind::Colon, "Expected ':' in static")?;
                let ty = self.parse_type()?;
                self.expect(&TokenKind::Eq, "Expected '=' in static")?;
                let init = self.parse_expr(true)?;
                self.expect(&TokenKind::Semi, "Expected ';' after static")?;
                items.push(Item::GlobalVar {
                    name,
                    ty,
                    init,
                    is_extern: false,
                    is_static: !is_pub,
                });
            }
            _ => {
                return Err(self.err(format!(
                    "Unexpected top-level token {:?}",
                    self.peek_kind()
                )));
            }
        }
        Ok(())
    }

    fn skip_until_semi(&mut self) {
        let mut brace_depth = 0usize;
        while !self.check(&TokenKind::Eof) {
            match self.peek_kind() {
                TokenKind::LBrace => {
                    brace_depth += 1;
                    self.advance();
                }
                TokenKind::RBrace => {
                    brace_depth = brace_depth.saturating_sub(1);
                    self.advance();
                }
                TokenKind::Semi if brace_depth == 0 => {
                    self.advance();
                    break;
                }
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn parse_type_alias(&mut self) -> Result<Item, TranspileError> {
        self.expect(&TokenKind::KwType, "Expected 'type'")?;
        let name = self.expect_ident("Expected type alias name")?;
        if self.check(&TokenKind::Lt) {
            let _ = self.parse_generic_params()?;
        }
        self.expect(&TokenKind::Eq, "Expected '=' in type alias")?;
        let ty = self.parse_type()?;
        self.expect(&TokenKind::Semi, "Expected ';' after type alias")?;
        Ok(Item::TypeAlias { name, ty })
    }

    fn parse_generic_params(&mut self) -> Result<Vec<String>, TranspileError> {
        let mut params = Vec::new();
        if !self.eat(&TokenKind::Lt) {
            return Ok(params);
        }
        let mut depth = 1usize;
        while depth > 0 && !self.check(&TokenKind::Eof) {
            if let TokenKind::Ident(name) = self.peek_kind().clone() {
                self.advance();
                params.push(name);
                // Skip optional trait bounds `: Copy + PartialOrd`
                if self.eat(&TokenKind::Colon) {
                    let mut inner_depth = 0usize;
                    while !self.check(&TokenKind::Eof) {
                        if inner_depth == 0
                            && (self.check(&TokenKind::Comma) || self.check(&TokenKind::Gt))
                        {
                            break;
                        }
                        match self.peek_kind() {
                            TokenKind::Lt | TokenKind::LParen => inner_depth += 1,
                            TokenKind::Gt | TokenKind::RParen => {
                                if inner_depth == 0 {
                                    break;
                                }
                                inner_depth -= 1;
                            }
                            _ => {}
                        }
                        self.advance();
                    }
                }
                let _ = self.eat(&TokenKind::Comma);
            } else if self.eat(&TokenKind::Gt) {
                depth -= 1;
            } else if self.eat(&TokenKind::Lt) {
                depth += 1;
            } else {
                self.advance();
            }
        }
        Ok(params)
    }

    fn skip_where_clause(&mut self) {
        if !self.eat(&TokenKind::KwWhere) {
            return;
        }
        while !self.check(&TokenKind::LBrace)
            && !self.check(&TokenKind::Semi)
            && !self.check(&TokenKind::Eof)
        {
            self.advance();
        }
    }

    fn parse_const(&mut self) -> Result<ConstDef, TranspileError> {
        self.expect(&TokenKind::KwConst, "Expected 'const'")?;
        let name = self.expect_ident("Expected constant name")?;
        self.expect(&TokenKind::Colon, "Expected ':' in const")?;
        let ty = self.parse_type()?;
        self.expect(&TokenKind::Eq, "Expected '=' in const")?;
        let value = self.parse_expr(true)?;
        self.expect(&TokenKind::Semi, "Expected ';' after const")?;
        Ok(ConstDef { name, ty, value })
    }

    fn parse_struct(&mut self) -> Result<StructDef, TranspileError> {
        self.expect(&TokenKind::KwStruct, "Expected 'struct'")?;
        let name = self.expect_ident("Expected struct name")?;
        let template_params = self.parse_generic_params()?;
        self.skip_where_clause();
        self.expect(&TokenKind::LBrace, "Expected '{' in struct")?;
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let is_pub = self.eat_visibility();
            let fname = self.expect_ident("Expected field name")?;
            self.expect(&TokenKind::Colon, "Expected ':' after field name")?;
            let ty = self.parse_type()?;
            fields.push(Field {
                name: fname,
                ty,
                is_pub,
                default_init: None,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after struct fields")?;
        Ok(StructDef {
            name,
            fields,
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
            is_forward_decl: false,
            is_repr_c: false,
        })
    }

    fn parse_enum(&mut self) -> Result<EnumDef, TranspileError> {
        self.expect(&TokenKind::KwEnum, "Expected 'enum'")?;
        let name = self.expect_ident("Expected enum name")?;
        self.expect(&TokenKind::LBrace, "Expected '{' in enum")?;
        let mut variants = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let vname = self.expect_ident("Expected variant name")?;
            let fields = if self.eat(&TokenKind::LParen) {
                let mut tys = Vec::new();
                while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                    tys.push(self.parse_type()?);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "Expected ')' after tuple variant")?;
                EnumVariantKind::Tuple(tys)
            } else if self.eat(&TokenKind::LBrace) {
                let mut sfields = Vec::new();
                while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
                    let fname = self.expect_ident("Expected variant field name")?;
                    self.expect(&TokenKind::Colon, "Expected ':' in variant field")?;
                    let ty = self.parse_type()?;
                    sfields.push(Field {
                        name: fname,
                        ty,
                        is_pub: true,
                        default_init: None,
                    });
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RBrace, "Expected '}' after struct variant")?;
                EnumVariantKind::Struct(sfields)
            } else {
                EnumVariantKind::Unit
            };
            variants.push(EnumVariant {
                name: vname,
                fields,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after enum")?;
        Ok(EnumDef { name, variants, is_repr_c: false })
    }

    fn parse_impl(&mut self) -> Result<ImplBlock, TranspileError> {
        self.expect(&TokenKind::KwImpl, "Expected 'impl'")?;
        let template_params = self.parse_generic_params()?;
        let target = self.expect_ident("Expected impl target type")?;
        if self.check(&TokenKind::Lt) {
            let _ = self.parse_generic_params()?;
        }
        self.skip_where_clause();
        self.expect(&TokenKind::LBrace, "Expected '{' in impl")?;
        let mut methods = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let is_pub = self.eat_visibility();
            methods.push(self.parse_function(is_pub)?);
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after impl")?;
        Ok(ImplBlock {
            target,
            template_params,
            methods,
        })
    }

    fn parse_function(&mut self, is_pub: bool) -> Result<FunctionDef, TranspileError> {
        self.expect(&TokenKind::KwFn, "Expected 'fn'")?;
        let name = self.expect_ident("Expected function name")?;
        let template_params = self.parse_generic_params()?;
        self.expect(&TokenKind::LParen, "Expected '(' after function name")?;

        let mut receiver = Receiver::None;
        let mut params = Vec::new();

        if !self.check(&TokenKind::RParen) {
            // Check receiver: &self, &mut self, self, mut self
            if self.check(&TokenKind::Amp) && matches!(self.peek_next_kind(), TokenKind::KwSelf | TokenKind::KwMut) {
                self.advance(); // &
                if self.eat(&TokenKind::KwMut) {
                    self.expect(&TokenKind::KwSelf, "Expected 'self' after '&mut'")?;
                    receiver = Receiver::MutRef;
                } else {
                    self.expect(&TokenKind::KwSelf, "Expected 'self' after '&'")?;
                    receiver = Receiver::Ref;
                }
                let _ = self.eat(&TokenKind::Comma);
            } else if self.check(&TokenKind::KwSelf)
                || (self.check(&TokenKind::KwMut) && matches!(self.peek_next_kind(), TokenKind::KwSelf))
            {
                let _ = self.eat(&TokenKind::KwMut);
                self.expect(&TokenKind::KwSelf, "Expected 'self'")?;
                receiver = Receiver::Value;
                let _ = self.eat(&TokenKind::Comma);
            }

            while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                let mutable = self.eat(&TokenKind::KwMut);
                let pname = self.expect_ident("Expected parameter name")?;
                self.expect(&TokenKind::Colon, "Expected ':' after parameter name")?;
                let ty = self.parse_type()?;
                params.push(Param {
                    name: pname,
                    ty,
                    mutable,
                    default_val: None,
                });
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "Expected ')' after parameters")?;

        let return_type = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            Type::Void
        };
        self.skip_where_clause();

        let body = self.parse_block()?;
        let is_const_method = matches!(receiver, Receiver::Ref);
        Ok(FunctionDef {
            name,
            receiver,
            params,
            return_type,
            body,
            is_pub,
            is_const_method,
            is_constructor: false,
            is_move_ctor: false,
            is_virtual: false,
            is_override: false,
            template_params,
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
        })
    }

    fn parse_type(&mut self) -> Result<Type, TranspileError> {
        if self.eat(&TokenKind::Amp) {
            let mutable = self.eat(&TokenKind::KwMut);
            // Special-case &str -> Type::String
            if !mutable {
                if let TokenKind::Ident(s) = self.peek_kind() {
                    if s == "str" {
                        self.advance();
                        return Ok(Type::String);
                    }
                }
            }
            if self.eat(&TokenKind::LBracket) {
                let inner = self.parse_type()?;
                self.expect(&TokenKind::RBracket, "Expected ']' in slice type")?;
                return Ok(Type::Ref {
                    inner: Box::new(Type::Vec(Box::new(inner))),
                    mutable,
                });
            }
            let inner = self.parse_type()?;
            return Ok(Type::Ref {
                inner: Box::new(inner),
                mutable,
            });
        }

        if self.eat(&TokenKind::LBracket) {
            let inner = self.parse_type()?;
            if self.eat(&TokenKind::Semi) {
                let len = match self.peek_kind().clone() {
                    TokenKind::IntLit(n) if n >= 0 => {
                        self.advance();
                        Some(n as usize)
                    }
                    TokenKind::TypedIntLit(n, _) => {
                        self.advance();
                        Some(n as usize)
                    }
                    _ => return Err(self.err("Expected array length literal")),
                };
                self.expect(&TokenKind::RBracket, "Expected ']' after array type")?;
                return Ok(Type::Array(Box::new(inner), len));
            }
            self.expect(&TokenKind::RBracket, "Expected ']' in slice type")?;
            return Ok(Type::Vec(Box::new(inner)));
        }

        if self.eat(&TokenKind::KwFn) {
            self.expect(&TokenKind::LParen, "Expected '(' in fn pointer type")?;
            let mut params = Vec::new();
            while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                params.push(self.parse_type()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "Expected ')' in fn pointer type")?;
            let ret = if self.eat(&TokenKind::Arrow) {
                Box::new(self.parse_type()?)
            } else {
                Box::new(Type::Void)
            };
            return Ok(Type::FnPtr { params, ret });
        }

        if self.eat(&TokenKind::LParen) {
            if self.eat(&TokenKind::RParen) {
                return Ok(Type::Void);
            }
            let mut tys = Vec::new();
            loop {
                tys.push(self.parse_type()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                if self.check(&TokenKind::RParen) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "Expected ')' in tuple type")?;
            return Ok(Type::Tuple(tys));
        }

        if self.eat(&TokenKind::KwSelfType) {
            if self.check(&TokenKind::Lt) {
                let _ = self.skip_turbofish();
            }
            return Ok(Type::Named("Self".to_string()));
        }

        let name = if self.check(&TokenKind::KwSelf) && matches!(self.peek_next_kind(), TokenKind::ColonColon) {
            self.advance();
            "self".to_string()
        } else {
            self.expect_ident("Expected type name")?
        };
        // Handle qualified path like std::collections::HashMap or self::models::Foo
        let mut full_name = name;
        while self.eat(&TokenKind::ColonColon) {
            full_name = self.expect_ident("Expected type segment after '::'")?;
        }

        if self.eat(&TokenKind::Lt) {
            let mut args = vec![self.parse_type()?];
            while !self.check(&TokenKind::Gt) && !self.check(&TokenKind::Shr) {
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                if self.check(&TokenKind::Gt) || self.check(&TokenKind::Shr) {
                    break;
                }
                args.push(self.parse_type()?);
            }
            if self.check(&TokenKind::Shr) {
                self.tokens[self.pos].kind = TokenKind::Gt;
            } else {
                self.expect(&TokenKind::Gt, "Expected '>' closing generic type")?;
            }
            match full_name.as_str() {
                "Vec" if args.len() == 1 => return Ok(Type::Vec(Box::new(args.remove(0)))),
                "Option" if args.len() == 1 => return Ok(Type::Option(Box::new(args.remove(0)))),
                "BTreeSet" if args.len() == 1 => return Ok(Type::BTreeSet(Box::new(args.remove(0)))),
                "HashSet" if args.len() == 1 => return Ok(Type::HashSet(Box::new(args.remove(0)))),
                "VecDeque" if args.len() == 1 => return Ok(Type::Deque(Box::new(args.remove(0)))),
                "BinaryHeap" if args.len() == 1 => {
                    return Ok(Type::PriorityQueue(Box::new(args.remove(0))))
                }
                "Box" if args.len() == 1 => return Ok(Type::UniquePtr(Box::new(args.remove(0)))),
                "Arc" if args.len() == 1 => return Ok(Type::Arc(Box::new(args.remove(0)))),
                "Mutex" if args.len() == 1 => return Ok(Type::MutexOf(Box::new(args.remove(0)))),
                "JoinHandle" if args.len() == 1 => return Ok(Type::Thread),
                "HashMap" if args.len() == 2 => {
                    let v = args.pop().unwrap();
                    let k = args.pop().unwrap();
                    return Ok(Type::HashMap(Box::new(k), Box::new(v)));
                }
                "BTreeMap" if args.len() == 2 => {
                    let v = args.pop().unwrap();
                    let k = args.pop().unwrap();
                    return Ok(Type::BTreeMap(Box::new(k), Box::new(v)));
                }
                "Result" if args.len() == 2 => {
                    let e = args.pop().unwrap();
                    let t = args.pop().unwrap();
                    return Ok(Type::Result(Box::new(t), Box::new(e)));
                }
                _ => return Ok(Type::GenericNamed(full_name, args)),
            }
        }

        Ok(match full_name.as_str() {
            "bool" => Type::Bool,
            "char" => Type::Char,
            "i8" => Type::I8,
            "i16" => Type::I16,
            "i32" => Type::I32,
            "i64" => Type::I64,
            "isize" => Type::ISize,
            "u8" => Type::U8,
            "u16" => Type::U16,
            "u32" => Type::U32,
            "u64" => Type::U64,
            "usize" => Type::USize,
            "f32" => Type::F32,
            "f64" => Type::F64,
            "String" | "str" => Type::String,
            "AtomicBool" => Type::Atomic(Box::new(Type::Bool)),
            "AtomicI32" => Type::Atomic(Box::new(Type::I32)),
            "AtomicI64" => Type::Atomic(Box::new(Type::I64)),
            "AtomicU32" => Type::Atomic(Box::new(Type::U32)),
            "AtomicU64" => Type::Atomic(Box::new(Type::U64)),
            "AtomicUsize" => Type::Atomic(Box::new(Type::USize)),
            "AtomicIsize" => Type::Atomic(Box::new(Type::ISize)),
            _ => Type::Named(full_name),
        })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{'")?;
        let mut stmts = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Semi) {
                continue;
            }
            let stmt = self.parse_stmt()?;
            stmts.push(stmt);
        }
        self.expect(&TokenKind::RBrace, "Expected '}'")?;
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, TranspileError> {
        match self.peek_kind() {
            TokenKind::KwLet => self.parse_let(),
            TokenKind::KwReturn => {
                self.advance();
                if self.eat(&TokenKind::Semi) {
                    Ok(Stmt::Return(None))
                } else if self.check(&TokenKind::RBrace) {
                    Ok(Stmt::Return(None))
                } else {
                    let e = self.parse_expr(true)?;
                    let _ = self.eat(&TokenKind::Semi);
                    Ok(Stmt::Return(Some(e)))
                }
            }
            TokenKind::KwBreak => {
                self.advance();
                let _ = self.eat(&TokenKind::Semi);
                Ok(Stmt::Break)
            }
            TokenKind::KwContinue => {
                self.advance();
                let _ = self.eat(&TokenKind::Semi);
                Ok(Stmt::Continue)
            }
            TokenKind::KwIf => self.parse_if(),
            TokenKind::KwWhile => self.parse_while(),
            TokenKind::KwLoop => {
                self.advance();
                let body = self.parse_block()?;
                Ok(Stmt::Loop { body })
            }
            TokenKind::KwFor => self.parse_for(),
            TokenKind::KwMatch => self.parse_match(),
            _ => self.parse_expr_or_assign_stmt(),
        }
    }

    fn parse_let(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwLet, "Expected 'let'")?;
        if self.eat(&TokenKind::LParen) {
            let mut vars = Vec::new();
            while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                let _ = self.eat(&TokenKind::KwMut);
                vars.push(self.expect_ident("Expected tuple binding name")?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "Expected ')' in tuple destructuring")?;
            if self.eat(&TokenKind::Colon) {
                let _ = self.parse_type()?;
            }
            self.expect(&TokenKind::Eq, "Expected '=' in let tuple destructuring")?;
            let init = self.parse_expr(true)?;
            self.expect(&TokenKind::Semi, "Expected ';' after let statement")?;
            return Ok(Stmt::StructuredBind { vars, init });
        }
        let mutable = self.eat(&TokenKind::KwMut);
        let name = self.expect_ident("Expected variable name in let")?;
        let ty = if self.eat(&TokenKind::Colon) {
            self.parse_type()?
        } else {
            Type::Auto
        };
        let init = if self.eat(&TokenKind::Eq) {
            Some(self.parse_expr(true)?)
        } else {
            None
        };
        self.expect(&TokenKind::Semi, "Expected ';' after let statement")?;
        Ok(Stmt::VarDecl {
            name,
            ty,
            mutable,
            init,
        })
    }

    fn parse_if(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwIf, "Expected 'if'")?;
        if self.eat(&TokenKind::KwLet) {
            let pattern = self.parse_pattern()?;
            self.expect(&TokenKind::Eq, "Expected '=' in if let")?;
            let expr = self.parse_expr(false)?;
            let then_branch = self.parse_block()?;
            let else_branch = if self.eat(&TokenKind::KwElse) {
                if self.check(&TokenKind::KwIf) {
                    Some(vec![self.parse_if()?])
                } else {
                    Some(self.parse_block()?)
                }
            } else {
                None
            };
            let _ = self.eat(&TokenKind::Semi);
            if let Pattern::Some(binding) = pattern {
                return Ok(Stmt::IfLetSome {
                    binding,
                    expr,
                    then_branch,
                    else_branch,
                });
            }
            return Ok(Stmt::IfLet {
                pattern,
                expr,
                then_branch,
                else_branch,
            });
        }

        let cond = self.parse_expr(false)?;
        let then_branch = self.parse_block()?;
        let else_branch = if self.eat(&TokenKind::KwElse) {
            if self.check(&TokenKind::KwIf) {
                Some(vec![self.parse_if()?])
            } else {
                Some(self.parse_block()?)
            }
        } else {
            None
        };
        let _ = self.eat(&TokenKind::Semi);
        Ok(Stmt::If {
            cond,
            then_branch,
            else_branch,
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwWhile, "Expected 'while'")?;
        if self.eat(&TokenKind::KwLet) {
            self.expect(&TokenKind::KwSome, "Expected 'Some' in while let")?;
            self.expect(&TokenKind::LParen, "Expected '(' after Some")?;
            let binding = self.expect_ident("Expected binding name")?;
            self.expect(&TokenKind::RParen, "Expected ')' after binding")?;
            self.expect(&TokenKind::Eq, "Expected '=' in while let")?;
            let expr = self.parse_expr(false)?;
            let body = self.parse_block()?;
            return Ok(Stmt::WhileLetSome {
                binding,
                expr,
                body,
            });
        }
        let cond = self.parse_expr(false)?;
        let body = self.parse_block()?;
        Ok(Stmt::While { cond, body })
    }

    fn parse_for(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwFor, "Expected 'for'")?;
        let mut by_ref = false;
        let mut tuple_vars: Option<(String, String)> = None;
        let var = if self.eat(&TokenKind::Amp) {
            by_ref = true;
            self.expect_ident("Expected loop variable after '&'")?
        } else if self.eat(&TokenKind::LParen) {
            let _ = self.eat(&TokenKind::Amp);
            let _ = self.eat(&TokenKind::KwMut);
            let first = self.expect_ident("Expected first tuple loop variable")?;
            let second = if self.eat(&TokenKind::Comma) {
                let _ = self.eat(&TokenKind::Amp);
                let _ = self.eat(&TokenKind::KwMut);
                self.expect_ident("Expected second tuple loop variable")?
            } else {
                "_".to_string()
            };
            while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                self.advance();
            }
            self.expect(&TokenKind::RParen, "Expected ')' in for tuple")?;
            tuple_vars = Some((first.clone(), second));
            first
        } else {
            let _ = self.eat(&TokenKind::KwMut);
            self.expect_ident("Expected loop variable")?
        };
        self.expect(&TokenKind::KwIn, "Expected 'in' in for loop")?;

        // Detect parenthesized range `(start..end).rev()` / `(start..=end).step_by(s)`
        if tuple_vars.is_none() && self.check(&TokenKind::LParen) {
            let saved = self.pos;
            self.advance(); // (
            let r_start = self.parse_expr(false)?;
            let inclusive = if self.eat(&TokenKind::DotDotEq) {
                Some(true)
            } else if self.eat(&TokenKind::DotDot) {
                Some(false)
            } else {
                None
            };
            if let Some(incl) = inclusive {
                let r_end = self.parse_expr(false)?;
                self.expect(&TokenKind::RParen, "Expected ')' after range")?;
                if self.eat(&TokenKind::Dot) {
                    let mname = self.expect_ident("Expected range method")?;
                    let margs = self.parse_paren_args()?;
                    let body = self.parse_block()?;
                    if mname == "rev" {
                        return Ok(Stmt::ForRangeRev {
                            var,
                            start: r_start,
                            end: r_end,
                            inclusive: incl,
                            body,
                        });
                    }
                    if mname == "step_by" && margs.len() == 1 {
                        return Ok(Stmt::ForRange {
                            var,
                            start: r_start,
                            end: r_end,
                            inclusive: incl,
                            step: Some(margs.into_iter().next().unwrap()),
                            body,
                        });
                    }
                }
                let body = self.parse_block()?;
                return Ok(Stmt::ForRange {
                    var,
                    start: r_start,
                    end: r_end,
                    inclusive: incl,
                    step: None,
                    body,
                });
            } else {
                self.pos = saved;
            }
        }

        let start_expr = self.parse_expr(false)?;
        if self.eat(&TokenKind::DotDotEq) {
            let end_expr = self.parse_expr(false)?;
            let body = self.parse_block()?;
            return Ok(Stmt::ForRange {
                var,
                start: start_expr,
                end: end_expr,
                inclusive: true,
                step: None,
                body,
            });
        }
        if self.eat(&TokenKind::DotDot) {
            let end_expr = self.parse_expr(false)?;
            let body = self.parse_block()?;
            return Ok(Stmt::ForRange {
                var,
                start: start_expr,
                end: end_expr,
                inclusive: false,
                step: None,
                body,
            });
        }

        let (iterable, by_mut_ref) = match start_expr {
            Expr::Unary {
                op: UnaryOp::Ref,
                operand,
            } => {
                by_ref = true;
                (*operand, false)
            }
            Expr::Unary {
                op: UnaryOp::MutRef,
                operand,
            } => (*operand, true),
            other => (other, false),
        };
        let body = self.parse_block()?;

        if let Some((k_var, v_var)) = tuple_vars {
            if let Expr::MethodCall {
                receiver, method, ..
            } = &iterable
            {
                if method == "enumerate" {
                    let base = match receiver.as_ref() {
                        Expr::MethodCall {
                            receiver: inner_recv,
                            method: m2,
                            ..
                        } if m2 == "iter" || m2 == "iter_mut" || m2 == "chars" => {
                            (**inner_recv).clone()
                        }
                        other => other.clone(),
                    };
                    return Ok(Stmt::ForEnumerate {
                        idx_var: k_var,
                        val_var: v_var,
                        iterable: base,
                        body,
                    });
                }
            }
            return Ok(Stmt::ForEachKV {
                k_var,
                v_var,
                iterable,
                body,
            });
        }

        Ok(Stmt::ForEach {
            var,
            by_ref,
            by_mut_ref,
            iterable,
            body,
        })
    }

    fn parse_match(&mut self) -> Result<Stmt, TranspileError> {
        self.expect(&TokenKind::KwMatch, "Expected 'match'")?;
        let expr = self.parse_expr(false)?;
        let arms = self.parse_match_arms()?;
        let _ = self.eat(&TokenKind::Semi);
        Ok(Stmt::Match { expr, arms })
    }

    fn parse_match_arms(&mut self) -> Result<Vec<MatchArm>, TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{' in match")?;
        let mut arms = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let pattern = self.parse_pattern()?;
            let guard = if self.eat(&TokenKind::KwIf) {
                Some(self.parse_expr(false)?)
            } else {
                None
            };
            self.expect(&TokenKind::FatArrow, "Expected '=>' after match pattern")?;
            let body = if self.check(&TokenKind::LBrace) {
                self.parse_block()?
            } else {
                let stmt = match self.peek_kind() {
                    TokenKind::KwReturn => {
                        self.advance();
                        let e = self.parse_expr(true)?;
                        Stmt::Return(Some(e))
                    }
                    TokenKind::KwBreak => {
                        self.advance();
                        Stmt::Break
                    }
                    TokenKind::KwContinue => {
                        self.advance();
                        Stmt::Continue
                    }
                    _ => {
                        if let TokenKind::Ident(name) = self.peek_kind().clone() {
                            if matches!(self.peek_next_kind(), TokenKind::Bang)
                                && (name == "println" || name == "print")
                            {
                                let newline = name == "println";
                                self.advance();
                                self.advance();
                                let args = self.parse_paren_args()?;
                                let (fmt, rest) = if args.is_empty() {
                                    (None, Vec::new())
                                } else if let Expr::StringLit(s) = args[0].clone() {
                                    (Some(s), args[1..].to_vec())
                                } else {
                                    (None, args)
                                };
                                Stmt::Print {
                                    newline,
                                    format: fmt,
                                    args: rest,
                                }
                            } else {
                                let e = self.parse_expr(true)?;
                                Stmt::TailExpr(e)
                            }
                        } else {
                            let e = self.parse_expr(true)?;
                            Stmt::TailExpr(e)
                        }
                    }
                };
                vec![stmt]
            };
            let _ = self.eat(&TokenKind::Comma);
            arms.push(MatchArm {
                pattern,
                guard,
                body,
            });
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after match")?;
        Ok(arms)
    }

    fn parse_pattern(&mut self) -> Result<Pattern, TranspileError> {
        let first = self.parse_single_pattern()?;
        if self.check(&TokenKind::Pipe) {
            let mut pats = vec![first];
            while self.eat(&TokenKind::Pipe) {
                pats.push(self.parse_single_pattern()?);
            }
            Ok(Pattern::Or(pats))
        } else {
            Ok(first)
        }
    }

    fn parse_single_pattern(&mut self) -> Result<Pattern, TranspileError> {
        match self.peek_kind().clone() {
            TokenKind::Ident(s) if s == "_" => {
                self.advance();
                Ok(Pattern::Wildcard)
            }
            TokenKind::KwTrue => {
                self.advance();
                Ok(Pattern::BoolLit(true))
            }
            TokenKind::KwFalse => {
                self.advance();
                Ok(Pattern::BoolLit(false))
            }
            TokenKind::CharLit(c) => {
                self.advance();
                if self.eat(&TokenKind::DotDotEq) {
                    if let TokenKind::CharLit(end_c) = self.peek_kind().clone() {
                        self.advance();
                        return Ok(Pattern::CharRange {
                            start: c,
                            end: end_c,
                            inclusive: true,
                        });
                    }
                    return Err(self.err("Expected char literal after '..=' in pattern"));
                }
                if self.eat(&TokenKind::DotDot) {
                    if let TokenKind::CharLit(end_c) = self.peek_kind().clone() {
                        self.advance();
                        return Ok(Pattern::CharRange {
                            start: c,
                            end: end_c,
                            inclusive: false,
                        });
                    }
                    return Err(self.err("Expected char literal after '..' in pattern"));
                }
                Ok(Pattern::CharLit(c))
            }
            TokenKind::StringLit(s) => {
                self.advance();
                Ok(Pattern::StringLit(s))
            }
            TokenKind::KwNone => {
                self.advance();
                Ok(Pattern::None)
            }
            TokenKind::KwSome => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after Some")?;
                let _ = self.eat(&TokenKind::KwRef);
                let _ = self.eat(&TokenKind::KwMut);
                let binding = self.expect_ident("Expected binding in Some pattern")?;
                self.expect(&TokenKind::RParen, "Expected ')' after Some binding")?;
                Ok(Pattern::Some(binding))
            }
            TokenKind::KwOk => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after Ok")?;
                let _ = self.eat(&TokenKind::KwRef);
                let _ = self.eat(&TokenKind::KwMut);
                let binding = self.expect_ident("Expected binding in Ok pattern")?;
                self.expect(&TokenKind::RParen, "Expected ')' after Ok binding")?;
                Ok(Pattern::Ok(binding))
            }
            TokenKind::KwErr => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after Err")?;
                let _ = self.eat(&TokenKind::KwRef);
                let _ = self.eat(&TokenKind::KwMut);
                let binding = self.expect_ident("Expected binding in Err pattern")?;
                self.expect(&TokenKind::RParen, "Expected ')' after Err binding")?;
                Ok(Pattern::Err(binding))
            }
            TokenKind::Minus => {
                self.advance();
                if let TokenKind::IntLit(n) = self.peek_kind().clone() {
                    self.advance();
                    let start = -n;
                    if self.eat(&TokenKind::DotDotEq) {
                        let end = self.parse_signed_int()?;
                        return Ok(Pattern::Range {
                            start,
                            end,
                            inclusive: true,
                        });
                    }
                    if self.eat(&TokenKind::DotDot) {
                        let end = self.parse_signed_int()?;
                        return Ok(Pattern::Range {
                            start,
                            end,
                            inclusive: false,
                        });
                    }
                    Ok(Pattern::IntLit(start))
                } else {
                    Err(self.err("Expected integer after '-' in pattern"))
                }
            }
            TokenKind::IntLit(n) => {
                self.advance();
                if self.eat(&TokenKind::DotDotEq) {
                    let end = self.parse_signed_int()?;
                    return Ok(Pattern::Range {
                        start: n,
                        end,
                        inclusive: true,
                    });
                }
                if self.eat(&TokenKind::DotDot) {
                    let end = self.parse_signed_int()?;
                    return Ok(Pattern::Range {
                        start: n,
                        end,
                        inclusive: false,
                    });
                }
                Ok(Pattern::IntLit(n))
            }
            TokenKind::Ident(first) => {
                self.advance();
                if self.check(&TokenKind::ColonColon) {
                    let mut segments = vec![first];
                    while self.eat(&TokenKind::ColonColon) {
                        segments.push(self.expect_ident("Expected enum variant name")?);
                    }
                    let variant = segments.pop().unwrap();
                    let enum_name = segments.pop();
                    if self.check(&TokenKind::LBrace) {
                        let fields = self.parse_struct_pattern_fields()?;
                        return Ok(Pattern::StructVariant {
                            enum_name,
                            variant,
                            fields,
                        });
                    }
                    let bindings = self.parse_pattern_bindings()?;
                    Ok(Pattern::EnumVariant {
                        enum_name,
                        variant,
                        bindings,
                    })
                } else if self.check(&TokenKind::LBrace) {
                    let fields = self.parse_struct_pattern_fields()?;
                    Ok(Pattern::StructVariant {
                        enum_name: None,
                        variant: first,
                        fields,
                    })
                } else if self.check(&TokenKind::LParen) {
                    let bindings = self.parse_pattern_bindings()?;
                    Ok(Pattern::EnumVariant {
                        enum_name: None,
                        variant: first,
                        bindings,
                    })
                } else if first.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '_') {
                    Ok(Pattern::Binding(first))
                } else {
                    Ok(Pattern::EnumVariant {
                        enum_name: None,
                        variant: first,
                        bindings: Vec::new(),
                    })
                }
            }
            _ => Err(self.err(format!("Unsupported match pattern {:?}", self.peek_kind()))),
        }
    }

    fn parse_signed_int(&mut self) -> Result<i64, TranspileError> {
        let neg = self.eat(&TokenKind::Minus);
        match self.peek_kind().clone() {
            TokenKind::IntLit(n) => {
                self.advance();
                Ok(if neg { -n } else { n })
            }
            _ => Err(self.err("Expected integer in range pattern")),
        }
    }

    fn parse_pattern_bindings(&mut self) -> Result<Vec<String>, TranspileError> {
        let mut bindings = Vec::new();
        if self.eat(&TokenKind::LParen) {
            while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                let _ = self.eat(&TokenKind::KwRef);
                let _ = self.eat(&TokenKind::KwMut);
                bindings.push(self.expect_ident("Expected binding in enum pattern")?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "Expected ')' after pattern bindings")?;
        }
        Ok(bindings)
    }

    fn parse_struct_pattern_fields(&mut self) -> Result<Vec<(String, String)>, TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{' in struct variant pattern")?;
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::DotDot) {
                break;
            }
            let _ = self.eat(&TokenKind::KwRef);
            let _ = self.eat(&TokenKind::KwMut);
            let fname = self.expect_ident("Expected field name in struct variant pattern")?;
            let alias = if self.eat(&TokenKind::Colon) {
                let _ = self.eat(&TokenKind::KwRef);
                let _ = self.eat(&TokenKind::KwMut);
                self.expect_ident("Expected binding name after ':'")?
            } else {
                fname.clone()
            };
            fields.push((fname, alias));
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after struct variant pattern")?;
        Ok(fields)
    }

    fn parse_expr_or_assign_stmt(&mut self) -> Result<Stmt, TranspileError> {
        // Check macro statements: println!, print!, assert!, assert_eq!
        if let TokenKind::Ident(name) = self.peek_kind().clone() {
            if matches!(self.peek_next_kind(), TokenKind::Bang) {
                if name == "println" || name == "print" {
                    let newline = name == "println";
                    self.advance(); // ident
                    self.advance(); // !
                    let args = self.parse_paren_args()?;
                    let _ = self.eat(&TokenKind::Semi);
                    if args.is_empty() {
                        return Ok(Stmt::Print {
                            newline,
                            format: None,
                            args: Vec::new(),
                        });
                    }
                    let (fmt, rest) = match args[0].clone() {
                        Expr::StringLit(s) => (Some(s), args[1..].to_vec()),
                        _ => (None, args),
                    };
                    return Ok(Stmt::Print {
                        newline,
                        format: fmt,
                        args: rest,
                    });
                }
                if name == "assert_eq" || name == "assert_ne" {
                    let is_eq = name == "assert_eq";
                    self.advance();
                    self.advance();
                    let args = self.parse_paren_args()?;
                    let _ = self.eat(&TokenKind::Semi);
                    if args.len() >= 2 {
                        return Ok(if is_eq {
                            Stmt::AssertEq {
                                left: args[0].clone(),
                                right: args[1].clone(),
                            }
                        } else {
                            Stmt::AssertNe {
                                left: args[0].clone(),
                                right: args[1].clone(),
                            }
                        });
                    }
                }
                if name == "assert" {
                    self.advance();
                    self.advance();
                    let args = self.parse_paren_args()?;
                    let _ = self.eat(&TokenKind::Semi);
                    if let Some(cond) = args.into_iter().next() {
                        return Ok(Stmt::Assert { cond });
                    }
                }
            }
        }

        let lhs = self.parse_expr(true)?;
        let assign_op = match self.peek_kind() {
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

        if let Some(op) = assign_op {
            self.advance();
            let rhs = self.parse_expr(true)?;
            self.expect(&TokenKind::Semi, "Expected ';' after assignment")?;
            return Ok(Stmt::Assign {
                target: lhs,
                op,
                value: rhs,
            });
        }

        if self.eat(&TokenKind::Semi) {
            Ok(Stmt::ExprStmt(lhs))
        } else {
            Ok(Stmt::TailExpr(lhs))
        }
    }

    fn parse_paren_args(&mut self) -> Result<Vec<Expr>, TranspileError> {
        self.expect(&TokenKind::LParen, "Expected '('")?;
        let mut args = Vec::new();
        while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
            args.push(self.parse_expr(true)?);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "Expected ')'")?;
        Ok(args)
    }

    pub fn parse_expr(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        if self.check(&TokenKind::KwIf) {
            return self.parse_if_expr(allow_struct_lit);
        }
        if self.check(&TokenKind::KwMatch) {
            return self.parse_match_expr();
        }
        if (self.check(&TokenKind::KwMove)
            && matches!(self.peek_next_kind(), TokenKind::Pipe | TokenKind::OrOr))
            || self.check(&TokenKind::Pipe)
            || self.check(&TokenKind::OrOr)
        {
            return self.parse_closure();
        }
        self.parse_or(allow_struct_lit)
    }

    fn parse_match_expr(&mut self) -> Result<Expr, TranspileError> {
        self.expect(&TokenKind::KwMatch, "Expected 'match'")?;
        let expr = self.parse_expr(false)?;
        let arms = self.parse_match_arms()?;
        Ok(Expr::MatchExpr {
            expr: Box::new(expr),
            arms,
        })
    }

    fn parse_closure(&mut self) -> Result<Expr, TranspileError> {
        let is_move = self.eat(&TokenKind::KwMove);
        let mut params = Vec::new();
        if self.eat(&TokenKind::OrOr) {
            // empty parameter list ||
        } else {
            self.expect(&TokenKind::Pipe, "Expected '|' starting closure")?;
            while !self.check(&TokenKind::Pipe) && !self.check(&TokenKind::Eof) {
                let mutable = self.eat(&TokenKind::KwMut);
                let pname = self.expect_ident("Expected closure parameter name")?;
                let ty = if self.eat(&TokenKind::Colon) {
                    self.parse_type()?
                } else {
                    Type::Auto
                };
                params.push(Param {
                    name: pname,
                    ty,
                    mutable,
                    default_val: None,
                });
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::Pipe, "Expected '|' closing closure parameters")?;
        }
        let return_type = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            Type::Auto
        };
        let body = if self.check(&TokenKind::LBrace) {
            self.parse_block()?
        } else {
            vec![Stmt::TailExpr(self.parse_expr(true)?)]
        };
        Ok(Expr::Lambda {
            default_capture: if is_move {
                CaptureDefault::ByValue
            } else {
                CaptureDefault::ByRef
            },
            captures: Vec::new(),
            params,
            return_type,
            is_mutable: false,
            body,
        })
    }

    fn parse_if_expr(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        self.expect(&TokenKind::KwIf, "Expected 'if'")?;
        let cond = self.parse_expr(false)?;
        let then_branch = self.parse_block()?;
        self.expect(&TokenKind::KwElse, "Expected 'else' in if expression")?;
        let else_branch = if self.check(&TokenKind::KwIf) {
            vec![Stmt::TailExpr(self.parse_if_expr(allow_struct_lit)?)]
        } else {
            self.parse_block()?
        };
        if then_branch.len() == 1 && else_branch.len() == 1 {
            if let (Stmt::TailExpr(t), Stmt::TailExpr(e)) = (&then_branch[0], &else_branch[0]) {
                return Ok(Expr::Ternary {
                    cond: Box::new(cond),
                    then_expr: Box::new(t.clone()),
                    else_expr: Box::new(e.clone()),
                });
            }
        }
        Ok(Expr::IfExpr {
            cond: Box::new(cond),
            then_branch,
            else_branch,
        })
    }

    fn parse_or(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_and(allow_struct_lit)?;
        while self.eat(&TokenKind::OrOr) {
            let right = self.parse_and(allow_struct_lit)?;
            left = Expr::Binary {
                op: BinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_bitor(allow_struct_lit)?;
        while self.eat(&TokenKind::AndAnd) {
            let right = self.parse_bitor(allow_struct_lit)?;
            left = Expr::Binary {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_bitor(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_bitxor(allow_struct_lit)?;
        while self.eat(&TokenKind::Pipe) {
            let right = self.parse_bitxor(allow_struct_lit)?;
            left = Expr::Binary {
                op: BinOp::BitOr,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_bitxor(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_bitand(allow_struct_lit)?;
        while self.eat(&TokenKind::Caret) {
            let right = self.parse_bitand(allow_struct_lit)?;
            left = Expr::Binary {
                op: BinOp::BitXor,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_bitand(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_eq(allow_struct_lit)?;
        while self.eat(&TokenKind::Amp) {
            let right = self.parse_eq(allow_struct_lit)?;
            left = Expr::Binary {
                op: BinOp::BitAnd,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_eq(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_rel(allow_struct_lit)?;
        loop {
            let op = if self.eat(&TokenKind::EqEq) {
                BinOp::Eq
            } else if self.eat(&TokenKind::NotEq) {
                BinOp::Ne
            } else {
                break;
            };
            let right = self.parse_rel(allow_struct_lit)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_rel(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_shift(allow_struct_lit)?;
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
            let right = self.parse_shift(allow_struct_lit)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_shift(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_add(allow_struct_lit)?;
        loop {
            let op = if self.eat(&TokenKind::Shl) {
                BinOp::Shl
            } else if self.eat(&TokenKind::Shr) {
                BinOp::Shr
            } else {
                break;
            };
            let right = self.parse_add(allow_struct_lit)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_add(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_mul(allow_struct_lit)?;
        loop {
            let op = if self.eat(&TokenKind::Plus) {
                BinOp::Add
            } else if self.eat(&TokenKind::Minus) {
                BinOp::Sub
            } else {
                break;
            };
            let right = self.parse_mul(allow_struct_lit)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut left = self.parse_cast(allow_struct_lit)?;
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
            let right = self.parse_cast(allow_struct_lit)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_cast(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut expr = self.parse_unary(allow_struct_lit)?;
        while self.eat(&TokenKind::KwAs) {
            let ty = self.parse_type()?;
            expr = Expr::Cast {
                expr: Box::new(expr),
                ty,
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        if self.eat(&TokenKind::Minus) {
            let operand = self.parse_unary(allow_struct_lit)?;
            return Ok(Expr::Unary {
                op: UnaryOp::Neg,
                operand: Box::new(operand),
            });
        }
        if self.eat(&TokenKind::Bang) {
            let operand = self.parse_unary(allow_struct_lit)?;
            return Ok(Expr::Unary {
                op: UnaryOp::Not,
                operand: Box::new(operand),
            });
        }
        if self.eat(&TokenKind::Amp) {
            let op = if self.eat(&TokenKind::KwMut) {
                UnaryOp::MutRef
            } else {
                UnaryOp::Ref
            };
            let operand = self.parse_unary(allow_struct_lit)?;
            return Ok(Expr::Unary {
                op,
                operand: Box::new(operand),
            });
        }
        if self.eat(&TokenKind::Star) {
            let operand = self.parse_unary(allow_struct_lit)?;
            return Ok(Expr::Unary {
                op: UnaryOp::Deref,
                operand: Box::new(operand),
            });
        }
        self.parse_postfix(allow_struct_lit)
    }

    fn parse_postfix(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        let mut expr = self.parse_primary(allow_struct_lit)?;
        loop {
            if self.eat(&TokenKind::Dot) {
                if let TokenKind::IntLit(idx) = self.peek_kind().clone() {
                    self.advance();
                    expr = Expr::TupleGet {
                        index: idx as usize,
                        tuple: Box::new(expr),
                    };
                    continue;
                }
                let member = self.expect_ident("Expected field or method name after '.'")?;
                // Optional turbofish ::<T>
                if self.check(&TokenKind::ColonColon) && matches!(self.peek_next_kind(), TokenKind::Lt) {
                    self.advance(); // ::
                    self.skip_turbofish()?;
                }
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
            } else if self.eat(&TokenKind::Question) {
                expr = Expr::Try(Box::new(expr));
            } else if self.eat(&TokenKind::LBracket) {
                let index = self.parse_expr(true)?;
                self.expect(&TokenKind::RBracket, "Expected ']'")?;
                expr = Expr::Index {
                    object: Box::new(expr),
                    index: Box::new(index),
                };
            } else if self.check(&TokenKind::LParen) {
                let args = self.parse_paren_args()?;
                expr = Expr::Call {
                    func: Box::new(expr),
                    args,
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn skip_turbofish(&mut self) -> Result<(), TranspileError> {
        self.expect(&TokenKind::Lt, "Expected '<' in turbofish")?;
        let mut depth = 1usize;
        while depth > 0 && !self.check(&TokenKind::Eof) {
            if self.eat(&TokenKind::Lt) {
                depth += 1;
            } else if self.eat(&TokenKind::Gt) {
                depth -= 1;
            } else {
                self.advance();
            }
        }
        Ok(())
    }

    fn parse_turbofish_types(&mut self) -> Result<Vec<Type>, TranspileError> {
        self.expect(&TokenKind::Lt, "Expected '<' in turbofish")?;
        let mut types = Vec::new();
        while !self.check(&TokenKind::Gt) && !self.check(&TokenKind::Shr) && !self.check(&TokenKind::Eof) {
            types.push(self.parse_type()?);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if self.check(&TokenKind::Shr) {
            self.tokens[self.pos].kind = TokenKind::Gt;
        } else {
            self.expect(&TokenKind::Gt, "Expected '>' closing turbofish")?;
        }
        Ok(types)
    }

    fn parse_primary(&mut self, allow_struct_lit: bool) -> Result<Expr, TranspileError> {
        match self.peek_kind().clone() {
            TokenKind::IntLit(n) => {
                self.advance();
                Ok(Expr::IntLit(n))
            }
            TokenKind::TypedIntLit(n, ty) => {
                self.advance();
                Ok(Expr::UIntLit(n, ty))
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
            TokenKind::KwSelf => {
                self.advance();
                Ok(Expr::SelfRef)
            }
            TokenKind::KwNone => {
                self.advance();
                Ok(Expr::NoneExpr)
            }
            TokenKind::KwSome => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after Some")?;
                let inner = self.parse_expr(true)?;
                self.expect(&TokenKind::RParen, "Expected ')' after Some value")?;
                Ok(Expr::SomeExpr(Box::new(inner)))
            }
            TokenKind::KwOk => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after Ok")?;
                let inner = self.parse_expr(true)?;
                self.expect(&TokenKind::RParen, "Expected ')' after Ok value")?;
                Ok(Expr::OkExpr(Box::new(inner)))
            }
            TokenKind::KwErr => {
                self.advance();
                self.expect(&TokenKind::LParen, "Expected '(' after Err")?;
                let inner = self.parse_expr(true)?;
                self.expect(&TokenKind::RParen, "Expected ')' after Err value")?;
                Ok(Expr::ErrExpr(Box::new(inner)))
            }
            TokenKind::LParen => {
                self.advance();
                if self.eat(&TokenKind::RParen) {
                    return Ok(Expr::TupleLit(Vec::new()));
                }
                let first = self.parse_expr(true)?;
                if self.eat(&TokenKind::Comma) {
                    let mut elems = vec![first];
                    while !self.check(&TokenKind::RParen) && !self.check(&TokenKind::Eof) {
                        elems.push(self.parse_expr(true)?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "Expected ')'")?;
                    Ok(Expr::TupleLit(elems))
                } else {
                    self.expect(&TokenKind::RParen, "Expected ')'")?;
                    Ok(first)
                }
            }
            TokenKind::LBracket => {
                self.advance();
                if self.eat(&TokenKind::RBracket) {
                    return Ok(Expr::ArrayLit {
                        elements: Vec::new(),
                        repeat: None,
                    });
                }
                let first = self.parse_expr(true)?;
                if self.eat(&TokenKind::Semi) {
                    let count = match self.peek_kind().clone() {
                        TokenKind::IntLit(n) if n >= 0 => {
                            self.advance();
                            n as usize
                        }
                        TokenKind::TypedIntLit(n, _) => {
                            self.advance();
                            n as usize
                        }
                        _ => return Err(self.err("Expected integer repeat count in array literal")),
                    };
                    self.expect(&TokenKind::RBracket, "Expected ']' after array repeat")?;
                    return Ok(Expr::ArrayLit {
                        elements: Vec::new(),
                        repeat: Some((Box::new(first), count)),
                    });
                }
                let mut elements = vec![first];
                while self.eat(&TokenKind::Comma) {
                    if self.check(&TokenKind::RBracket) {
                        break;
                    }
                    elements.push(self.parse_expr(true)?);
                }
                self.expect(&TokenKind::RBracket, "Expected ']'")?;
                Ok(Expr::ArrayLit {
                    elements,
                    repeat: None,
                })
            }
            TokenKind::KwSelfType => {
                self.advance();
                if allow_struct_lit && self.check(&TokenKind::LBrace) {
                    return self.parse_struct_lit("Self".to_string());
                }
                if self.eat(&TokenKind::ColonColon) {
                    let method = self.expect_ident("Expected associated item after Self::")?;
                    if self.check(&TokenKind::LParen) {
                        let args = self.parse_paren_args()?;
                        return Ok(Expr::StaticCall {
                            ty: "Self".to_string(),
                            method,
                            args,
                        });
                    }
                }
                Ok(Expr::Ident("Self".to_string()))
            }
            TokenKind::Ident(name) => {
                self.advance();
                // Macro invocation: vec![...], format!(...)
                if self.eat(&TokenKind::Bang) {
                    if name == "vec" {
                        return self.parse_vec_macro();
                    }
                    if name == "format" {
                        let args = self.parse_paren_args()?;
                        if let Some(Expr::StringLit(fmt)) = args.first().cloned() {
                            return Ok(Expr::Format {
                                format: fmt,
                                args: args[1..].to_vec(),
                            });
                        }
                        return Ok(Expr::Format {
                            format: String::new(),
                            args,
                        });
                    }
                    let args = self.parse_paren_args()?;
                    return Ok(Expr::Call {
                        func: Box::new(Expr::Ident(name)),
                        args,
                    });
                }

                // Qualified path: Foo::bar(...) or Foo::<i32>::new(...) or Enum::Variant
                if self.check(&TokenKind::ColonColon) {
                    let mut segments = vec![name];
                    let mut turbofish_args: Option<Vec<Type>> = None;
                    while self.eat(&TokenKind::ColonColon) {
                        if self.check(&TokenKind::Lt) {
                            let args = self.parse_turbofish_types()?;
                            if turbofish_args.is_none() {
                                turbofish_args = Some(args);
                            }
                            continue;
                        }
                        segments.push(self.expect_ident("Expected path segment after '::'")?);
                    }
                    if segments.len() >= 2 && segments[0] == "std" {
                        let last = segments.last().unwrap().as_str();
                        if last == "PI" {
                            return Ok(Expr::FloatLit(std::f64::consts::PI));
                        }
                        if last == "E" {
                            return Ok(Expr::FloatLit(std::f64::consts::E));
                        }
                    }
                    if segments.len() == 2 && segments[0] == "Ordering" {
                        let ord = match segments[1].as_str() {
                            "Less" => -1,
                            "Equal" => 0,
                            "Greater" => 1,
                            _ => 0,
                        };
                        return Ok(Expr::IntLit(ord));
                    }
                    let mut ty = segments[..segments.len() - 1].join("::");
                    let item = segments.last().unwrap().clone();
                    if ty == "Box" && item == "new" && self.check(&TokenKind::LParen) {
                        let args = self.parse_paren_args()?;
                        if args.len() == 1 {
                            return Ok(Expr::BoxNew(Box::new(args.into_iter().next().unwrap())));
                        }
                        return Ok(Expr::StaticCall {
                            ty,
                            method: item,
                            args,
                        });
                    }
                    if let Some(ref targs) = turbofish_args {
                        if !targs.is_empty() && !matches!(ty.as_str(), "Vec" | "HashMap" | "BTreeMap" | "BTreeSet" | "HashSet" | "VecDeque" | "BinaryHeap") {
                            let formatted: Vec<String> = targs.iter().map(crate::backend::cpp_gen::cpp_type).collect();
                            ty = format!("{}<{}>", ty, formatted.join(", "));
                        }
                    }
                    if self.check(&TokenKind::LParen) {
                        let args = self.parse_paren_args()?;
                        return Ok(Expr::StaticCall {
                            ty,
                            method: item,
                            args,
                        });
                    }
                    if allow_struct_lit && self.check(&TokenKind::LBrace) {
                        let Expr::StructLit { fields, .. } = self.parse_struct_lit(item.clone())? else {
                            unreachable!();
                        };
                        return Ok(Expr::StructVariantLit {
                            enum_name: ty,
                            variant: item,
                            fields,
                        });
                    }
                    return Ok(Expr::EnumVariant {
                        enum_name: ty,
                        variant: item,
                        args: Vec::new(),
                    });
                }

                // Struct literal: Point { x: 1, y: 2 }
                if allow_struct_lit
                    && self.check(&TokenKind::LBrace)
                    && name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                {
                    return self.parse_struct_lit(name);
                }

                Ok(Expr::Ident(name))
            }
            _ => Err(self.err(format!(
                "Unexpected token in expression: {:?}",
                self.peek_kind()
            ))),
        }
    }

    fn parse_struct_lit(&mut self, name: String) -> Result<Expr, TranspileError> {
        self.expect(&TokenKind::LBrace, "Expected '{' in struct literal")?;
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.check(&TokenKind::Eof) {
            let fname = self.expect_ident("Expected field name in struct literal")?;
            let fval = if self.eat(&TokenKind::Colon) {
                self.parse_expr(true)?
            } else {
                // Field init shorthand: `Point { x, y }`
                Expr::Ident(fname.clone())
            };
            fields.push((fname, fval));
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "Expected '}' after struct literal")?;
        Ok(Expr::StructLit { name, fields })
    }

    fn parse_vec_macro(&mut self) -> Result<Expr, TranspileError> {
        let close = if self.eat(&TokenKind::LBracket) {
            TokenKind::RBracket
        } else if self.eat(&TokenKind::LParen) {
            TokenKind::RParen
        } else {
            return Err(self.err("Expected '[' or '(' after vec!"));
        };

        if self.check(&close) {
            self.advance();
            return Ok(Expr::VecLit {
                elements: Vec::new(),
                repeat: None,
            });
        }

        let first = self.parse_expr(true)?;
        if self.eat(&TokenKind::Semi) {
            let count = self.parse_expr(true)?;
            self.expect(&close, "Expected closing bracket in vec! repeat")?;
            return Ok(Expr::VecLit {
                elements: Vec::new(),
                repeat: Some((Box::new(first), Box::new(count))),
            });
        }

        let mut elements = vec![first];
        while self.eat(&TokenKind::Comma) {
            if self.check(&close) {
                break;
            }
            elements.push(self.parse_expr(true)?);
        }
        self.expect(&close, "Expected closing bracket in vec!")?;
        Ok(Expr::VecLit {
            elements,
            repeat: None,
        })
    }
}
