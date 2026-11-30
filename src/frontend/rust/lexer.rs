use crate::diagnostics::{Span, TranspileError};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    IntLit(i64),
    TypedIntLit(u64, crate::ir::Type),
    FloatLit(f64),
    StringLit(String),
    CharLit(char),

    // Keywords
    KwFn,
    KwLet,
    KwMut,
    KwConst,
    KwStruct,
    KwEnum,
    KwImpl,
    KwPub,
    KwUse,
    KwMod,
    KwType,
    KwWhere,
    KwIf,
    KwElse,
    KwWhile,
    KwFor,
    KwIn,
    KwLoop,
    KwMatch,
    KwReturn,
    KwBreak,
    KwContinue,
    KwAs,
    KwTrue,
    KwFalse,
    KwSelf,
    KwSelfType,
    KwSome,
    KwNone,
    KwOk,
    KwErr,
    KwMove,
    KwRef,

    // Multi-char operators
    ColonColon,
    Arrow,
    FatArrow,
    DotDotEq,
    DotDot,
    EqEq,
    NotEq,
    Le,
    Ge,
    AndAnd,
    OrOr,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    AmpEq,
    PipeEq,
    CaretEq,
    ShlEq,
    ShrEq,
    Shl,
    Shr,

    // Single-char operators & punctuation
    Amp,
    Pipe,
    Caret,
    Bang,
    Question,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Lt,
    Gt,
    Eq,
    Dot,
    Comma,
    Semi,
    Colon,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,

    Attr(String),
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, TranspileError> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut line = 1usize;
    let mut col = 1usize;
    let mut tokens = Vec::new();

    while i < len {
        let ch = bytes[i] as char;

        // Whitespace
        if ch.is_ascii_whitespace() {
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
            continue;
        }

        // Line comment
        if ch == '/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        // Nested block comment
        if ch == '/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start_span = Span::new(line, col);
            let mut depth = 1usize;
            i += 2;
            col += 2;
            while i < len && depth > 0 {
                if bytes[i] == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                    col += 2;
                } else if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                    col += 2;
                } else {
                    if bytes[i] == b'\n' {
                        line += 1;
                        col = 1;
                    } else {
                        col += 1;
                    }
                    i += 1;
                }
            }
            if depth > 0 {
                return Err(TranspileError::new(
                    "rust-lexer",
                    "Unterminated block comment",
                    Some(start_span),
                ));
            }
            continue;
        }

        // Attributes (#[...] or #![...])
        if ch == '#' && i + 1 < len && (bytes[i + 1] == b'[' || bytes[i + 1] == b'!') {
            let attr_span = Span::new(line, col);
            i += 1;
            col += 1;
            let is_inner = if i < len && bytes[i] == b'!' {
                i += 1;
                col += 1;
                true
            } else {
                false
            };
            if i < len && bytes[i] == b'[' {
                let mut depth = 1usize;
                i += 1;
                col += 1;
                let inner_start = i;
                let mut inner_end = i;
                while i < len && depth > 0 {
                    if bytes[i] == b'[' {
                        depth += 1;
                    } else if bytes[i] == b']' {
                        depth -= 1;
                        if depth == 0 {
                            inner_end = i;
                        }
                    } else if bytes[i] == b'\n' {
                        line += 1;
                        col = 0;
                    }
                    i += 1;
                    col += 1;
                }
                if !is_inner && inner_end > inner_start {
                    let inner = source[inner_start..inner_end].trim();
                    let compact: String = inner.chars().filter(|c| !c.is_whitespace()).collect();
                    if matches!(compact.as_str(), "test" | "cfg(test)" | "repr(C)" | "no_mangle") {
                        tokens.push(Token {
                            kind: TokenKind::Attr(compact),
                            span: attr_span,
                        });
                    }
                }
            }
            continue;
        }

        let span = Span::new(line, col);

        // String literal
        if ch == '"' {
            let (s, new_i, new_line, new_col) = read_string(source, i, line, col)?;
            tokens.push(Token {
                kind: TokenKind::StringLit(s),
                span,
            });
            i = new_i;
            line = new_line;
            col = new_col;
            continue;
        }

        // Char literal (distinguish from lifetime like 'a)
        if ch == '\'' {
            if let Some((c, new_i, new_col)) = try_read_char(bytes, i, col)? {
                tokens.push(Token {
                    kind: TokenKind::CharLit(c),
                    span,
                });
                i = new_i;
                col = new_col;
                continue;
            }
        }

        // Number literal
        if ch.is_ascii_digit() {
            let (tok, new_i, new_col) = read_number(bytes, i, col, span)?;
            tokens.push(tok);
            i = new_i;
            col = new_col;
            continue;
        }

        // Identifier or keyword
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
                col += 1;
            }
            let word = &source[start..i];
            let kind = match word {
                "fn" => TokenKind::KwFn,
                "let" => TokenKind::KwLet,
                "mut" => TokenKind::KwMut,
                "const" => TokenKind::KwConst,
                "struct" => TokenKind::KwStruct,
                "enum" => TokenKind::KwEnum,
                "impl" => TokenKind::KwImpl,
                "pub" => TokenKind::KwPub,
                "use" => TokenKind::KwUse,
                "mod" => TokenKind::KwMod,
                "type" => TokenKind::KwType,
                "where" => TokenKind::KwWhere,
                "if" => TokenKind::KwIf,
                "else" => TokenKind::KwElse,
                "while" => TokenKind::KwWhile,
                "for" => TokenKind::KwFor,
                "in" => TokenKind::KwIn,
                "loop" => TokenKind::KwLoop,
                "match" => TokenKind::KwMatch,
                "return" => TokenKind::KwReturn,
                "break" => TokenKind::KwBreak,
                "continue" => TokenKind::KwContinue,
                "as" => TokenKind::KwAs,
                "true" => TokenKind::KwTrue,
                "false" => TokenKind::KwFalse,
                "self" => TokenKind::KwSelf,
                "Self" => TokenKind::KwSelfType,
                "Some" => TokenKind::KwSome,
                "None" => TokenKind::KwNone,
                "Ok" => TokenKind::KwOk,
                "Err" => TokenKind::KwErr,
                "move" => TokenKind::KwMove,
                "ref" => TokenKind::KwRef,
                _ => TokenKind::Ident(word.to_string()),
            };
            tokens.push(Token { kind, span });
            continue;
        }

        // 3-char operators
        if i + 2 < len {
            let three = &source[i..i + 3];
            let kind = match three {
                "..=" => Some(TokenKind::DotDotEq),
                "<<=" => Some(TokenKind::ShlEq),
                ">>=" => Some(TokenKind::ShrEq),
                _ => None,
            };
            if let Some(k) = kind {
                tokens.push(Token { kind: k, span });
                i += 3;
                col += 3;
                continue;
            }
        }

        // 2-char operators
        if i + 1 < len {
            let two = &source[i..i + 2];
            let kind = match two {
                "::" => Some(TokenKind::ColonColon),
                "->" => Some(TokenKind::Arrow),
                "=>" => Some(TokenKind::FatArrow),
                ".." => Some(TokenKind::DotDot),
                "==" => Some(TokenKind::EqEq),
                "!=" => Some(TokenKind::NotEq),
                "<=" => Some(TokenKind::Le),
                ">=" => Some(TokenKind::Ge),
                "&&" => Some(TokenKind::AndAnd),
                "||" => Some(TokenKind::OrOr),
                "+=" => Some(TokenKind::PlusEq),
                "-=" => Some(TokenKind::MinusEq),
                "*=" => Some(TokenKind::StarEq),
                "/=" => Some(TokenKind::SlashEq),
                "%=" => Some(TokenKind::PercentEq),
                "&=" => Some(TokenKind::AmpEq),
                "|=" => Some(TokenKind::PipeEq),
                "^=" => Some(TokenKind::CaretEq),
                "<<" => Some(TokenKind::Shl),
                ">>" => Some(TokenKind::Shr),
                _ => None,
            };
            if let Some(k) = kind {
                tokens.push(Token { kind: k, span });
                i += 2;
                col += 2;
                continue;
            }
        }

        // Single-char operators & punctuation
        let kind = match ch {
            '&' => TokenKind::Amp,
            '|' => TokenKind::Pipe,
            '^' => TokenKind::Caret,
            '!' => TokenKind::Bang,
            '?' => TokenKind::Question,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '=' => TokenKind::Eq,
            '.' => TokenKind::Dot,
            ',' => TokenKind::Comma,
            ';' => TokenKind::Semi,
            ':' => TokenKind::Colon,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            _ => {
                return Err(TranspileError::new(
                    "rust-lexer",
                    format!("Unexpected character '{}'", ch),
                    Some(span),
                ));
            }
        };
        tokens.push(Token { kind, span });
        i += 1;
        col += 1;
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(line, col),
    });
    Ok(tokens)
}

fn read_string(
    source: &str,
    mut i: usize,
    mut line: usize,
    mut col: usize,
) -> Result<(String, usize, usize, usize), TranspileError> {
    let start_span = Span::new(line, col);
    let bytes = source.as_bytes();
    let len = bytes.len();
    i += 1; // skip opening '"'
    col += 1;
    let mut out = String::new();
    while i < len {
        let b = bytes[i];
        if b == b'"' {
            return Ok((out, i + 1, line, col + 1));
        }
        if b == b'\\' {
            i += 1;
            col += 1;
            if i >= len {
                break;
            }
            let esc = bytes[i] as char;
            match esc {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                '\'' => out.push('\''),
                '0' => out.push('\0'),
                other => out.push(other),
            }
            i += 1;
            col += 1;
        } else {
            let ch = source[i..].chars().next().unwrap();
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    Err(TranspileError::new(
        "rust-lexer",
        "Unterminated string literal",
        Some(start_span),
    ))
}

fn try_read_char(
    bytes: &[u8],
    i: usize,
    col: usize,
) -> Result<Option<(char, usize, usize)>, TranspileError> {
    let len = bytes.len();
    if i + 2 < len && bytes[i + 1] == b'\\' && i + 3 < len && bytes[i + 3] == b'\'' {
        let c = match bytes[i + 2] as char {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '\\' => '\\',
            '\'' => '\'',
            '"' => '"',
            '0' => '\0',
            other => other,
        };
        return Ok(Some((c, i + 4, col + 4)));
    }
    if i + 2 < len && bytes[i + 2] == b'\'' && bytes[i + 1] != b'\\' {
        return Ok(Some((bytes[i + 1] as char, i + 3, col + 3)));
    }
    Ok(None)
}

fn parse_int_suffix(suffix: &str) -> Option<crate::ir::Type> {
    use crate::ir::Type;
    match suffix {
        "u8" => Some(Type::U8),
        "u16" => Some(Type::U16),
        "u32" => Some(Type::U32),
        "u64" => Some(Type::U64),
        "usize" => Some(Type::USize),
        "i8" => Some(Type::I8),
        "i16" => Some(Type::I16),
        "i32" => Some(Type::I32),
        "i64" => Some(Type::I64),
        "isize" => Some(Type::ISize),
        _ => None,
    }
}

fn read_number(
    bytes: &[u8],
    mut i: usize,
    mut col: usize,
    span: Span,
) -> Result<(Token, usize, usize), TranspileError> {
    let len = bytes.len();
    let mut raw = String::new();
    let mut is_float = false;

    // Hex / binary / octal prefix
    if bytes[i] == b'0' && i + 1 < len && (bytes[i + 1] == b'x' || bytes[i + 1] == b'b' || bytes[i + 1] == b'o') {
        let base_ch = bytes[i + 1] as char;
        i += 2;
        col += 2;
        while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
            if bytes[i] != b'_' {
                raw.push(bytes[i] as char);
            }
            i += 1;
            col += 1;
        }
        let suffix_start = i;
        if i < len && bytes[i].is_ascii_alphabetic() {
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
                col += 1;
            }
        }
        let suffix = std::str::from_utf8(&bytes[suffix_start..i]).unwrap_or("");
        let radix = match base_ch {
            'x' => 16,
            'b' => 2,
            _ => 8,
        };
        let val = u64::from_str_radix(&raw, radix).map_err(|_| {
            TranspileError::new("rust-lexer", format!("Invalid integer literal: {}", raw), Some(span))
        })?;
        let kind = if let Some(ty) = parse_int_suffix(suffix) {
            TokenKind::TypedIntLit(val, ty)
        } else if val > i64::MAX as u64 {
            TokenKind::TypedIntLit(val, crate::ir::Type::U64)
        } else {
            TokenKind::IntLit(val as i64)
        };
        return Ok((Token { kind, span }, i, col));
    }

    while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        if bytes[i] != b'_' {
            raw.push(bytes[i] as char);
        }
        i += 1;
        col += 1;
    }

    // Decimal point (but NOT `..` range operator)
    if i < len && bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
        is_float = true;
        raw.push('.');
        i += 1;
        col += 1;
        while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            if bytes[i] != b'_' {
                raw.push(bytes[i] as char);
            }
            i += 1;
            col += 1;
        }
    }

    // Scientific exponent
    if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
        is_float = true;
        raw.push('e');
        i += 1;
        col += 1;
        if i < len && (bytes[i] == b'+' || bytes[i] == b'-') {
            raw.push(bytes[i] as char);
            i += 1;
            col += 1;
        }
        while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            if bytes[i] != b'_' {
                raw.push(bytes[i] as char);
            }
            i += 1;
            col += 1;
        }
    }

    // Optional type suffix (i32, u64, usize, f64, f32, etc.)
    let suffix_start = i;
    let mut suffix = "";
    if i < len && bytes[i].is_ascii_alphabetic() {
        while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
            col += 1;
        }
        suffix = std::str::from_utf8(&bytes[suffix_start..i]).unwrap_or("");
        if suffix == "f32" || suffix == "f64" {
            is_float = true;
        }
    }

    if is_float {
        let val: f64 = raw.parse().map_err(|_| {
            TranspileError::new("rust-lexer", format!("Invalid float literal: {}", raw), Some(span))
        })?;
        Ok((Token { kind: TokenKind::FloatLit(val), span }, i, col))
    } else {
        let val: u64 = raw.parse().map_err(|_| {
            TranspileError::new("rust-lexer", format!("Invalid integer literal: {}", raw), Some(span))
        })?;
        let kind = if let Some(ty) = parse_int_suffix(suffix) {
            TokenKind::TypedIntLit(val, ty)
        } else if val > i64::MAX as u64 {
            TokenKind::TypedIntLit(val, crate::ir::Type::U64)
        } else {
            TokenKind::IntLit(val as i64)
        };
        Ok((Token { kind, span }, i, col))
    }
}
