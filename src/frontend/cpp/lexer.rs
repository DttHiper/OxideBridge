use crate::diagnostics::{Span, TranspileError};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    CharLit(char),

    // Keywords
    KwInt,
    KwLong,
    KwShort,
    KwChar,
    KwBool,
    KwFloat,
    KwDouble,
    KwVoid,
    KwUnsigned,
    KwSigned,
    KwAuto,
    KwConst,
    KwConstexpr,
    KwStatic,
    KwExtern,
    KwExplicit,
    KwStruct,
    KwClass,
    KwUnion,
    KwEnum,
    KwPublic,
    KwPrivate,
    KwProtected,
    KwIf,
    KwElse,
    KwFor,
    KwWhile,
    KwDo,
    KwSwitch,
    KwCase,
    KwDefault,
    KwBreak,
    KwContinue,
    KwReturn,
    KwTrue,
    KwFalse,
    KwNullptr,
    KwUsing,
    KwNamespace,
    KwThis,
    KwStaticCast,
    KwDynamicCast,
    KwNew,
    KwDelete,
    KwVirtual,
    KwOverride,
    KwTemplate,
    KwTypename,
    KwInline,
    KwTry,
    KwCatch,
    KwThrow,
    KwAlignas,
    KwSizeof,
    KwTypedef,
    KwNoexcept,
    KwMutable,
    KwOperator,
    KwCoYield,
    KwVaList,
    KwVaStart,
    KwVaArg,
    KwVaEnd,
    KwPtrdiffT,
    KwSizeT,
    KwInt8T,
    KwInt16T,
    KwInt32T,
    KwInt64T,
    KwUint8T,
    KwUint16T,
    KwUint32T,
    KwUint64T,

    // Multi-char operators
    Ellipsis,
    ColonColon,
    ArrowStar,
    Arrow,
    PlusPlus,
    MinusMinus,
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
    Tilde,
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
    Question,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,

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

        // Preprocessor directives (#include, #pragma, #define)
        if ch == '#' {
            while i < len && bytes[i] != b'\n' {
                if bytes[i] == b'\\' && i + 1 < len && bytes[i + 1] == b'\n' {
                    i += 2;
                    line += 1;
                    col = 1;
                } else {
                    i += 1;
                }
            }
            continue;
        }

        // Line comment
        if ch == '/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        // Block comment
        if ch == '/' && i + 1 < len && bytes[i + 1] == b'*' {
            let start_span = Span::new(line, col);
            i += 2;
            col += 2;
            let mut closed = false;
            while i < len {
                if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    i += 2;
                    col += 2;
                    closed = true;
                    break;
                }
                if bytes[i] == b'\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                i += 1;
            }
            if !closed {
                return Err(TranspileError::new(
                    "cpp-lexer",
                    "Unterminated block comment",
                    Some(start_span),
                ));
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

        // Char literal
        if ch == '\'' {
            let (c, new_i, new_col) = read_char(bytes, i, col, span)?;
            tokens.push(Token {
                kind: TokenKind::CharLit(c),
                span,
            });
            i = new_i;
            col = new_col;
            continue;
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
                "int" => TokenKind::KwInt,
                "long" => TokenKind::KwLong,
                "short" => TokenKind::KwShort,
                "char" => TokenKind::KwChar,
                "bool" => TokenKind::KwBool,
                "float" => TokenKind::KwFloat,
                "double" => TokenKind::KwDouble,
                "void" => TokenKind::KwVoid,
                "unsigned" => TokenKind::KwUnsigned,
                "signed" => TokenKind::KwSigned,
                "auto" => TokenKind::KwAuto,
                "const" => TokenKind::KwConst,
                "constexpr" => TokenKind::KwConstexpr,
                "static" => TokenKind::KwStatic,
                "extern" => TokenKind::KwExtern,
                "explicit" => TokenKind::KwExplicit,
                "struct" => TokenKind::KwStruct,
                "class" => TokenKind::KwClass,
                "union" => TokenKind::KwUnion,
                "enum" => TokenKind::KwEnum,
                "public" => TokenKind::KwPublic,
                "private" => TokenKind::KwPrivate,
                "protected" => TokenKind::KwProtected,
                "if" => TokenKind::KwIf,
                "else" => TokenKind::KwElse,
                "for" => TokenKind::KwFor,
                "while" => TokenKind::KwWhile,
                "do" => TokenKind::KwDo,
                "switch" => TokenKind::KwSwitch,
                "case" => TokenKind::KwCase,
                "default" => TokenKind::KwDefault,
                "break" => TokenKind::KwBreak,
                "continue" => TokenKind::KwContinue,
                "return" => TokenKind::KwReturn,
                "true" => TokenKind::KwTrue,
                "false" => TokenKind::KwFalse,
                "nullptr" => TokenKind::KwNullptr,
                "using" => TokenKind::KwUsing,
                "namespace" => TokenKind::KwNamespace,
                "this" => TokenKind::KwThis,
                "static_cast" => TokenKind::KwStaticCast,
                "dynamic_cast" => TokenKind::KwDynamicCast,
                "new" => TokenKind::KwNew,
                "delete" => TokenKind::KwDelete,
                "virtual" => TokenKind::KwVirtual,
                "override" => TokenKind::KwOverride,
                "template" => TokenKind::KwTemplate,
                "typename" => TokenKind::KwTypename,
                "inline" => TokenKind::KwInline,
                "try" => TokenKind::KwTry,
                "catch" => TokenKind::KwCatch,
                "throw" => TokenKind::KwThrow,
                "alignas" => TokenKind::KwAlignas,
                "sizeof" => TokenKind::KwSizeof,
                "typedef" => TokenKind::KwTypedef,
                "noexcept" => TokenKind::KwNoexcept,
                "mutable" => TokenKind::KwMutable,
                "operator" => TokenKind::KwOperator,
                "co_yield" => TokenKind::KwCoYield,
                "va_list" => TokenKind::KwVaList,
                "va_start" => TokenKind::KwVaStart,
                "va_arg" => TokenKind::KwVaArg,
                "va_end" => TokenKind::KwVaEnd,
                "ptrdiff_t" => TokenKind::KwPtrdiffT,
                "size_t" => TokenKind::KwSizeT,
                "int8_t" => TokenKind::KwInt8T,
                "int16_t" => TokenKind::KwInt16T,
                "int32_t" => TokenKind::KwInt32T,
                "int64_t" => TokenKind::KwInt64T,
                "uint8_t" => TokenKind::KwUint8T,
                "uint16_t" => TokenKind::KwUint16T,
                "uint32_t" => TokenKind::KwUint32T,
                "uint64_t" => TokenKind::KwUint64T,
                _ => TokenKind::Ident(word.to_string()),
            };
            tokens.push(Token { kind, span });
            continue;
        }

        // 3-char operators `...`, `<<=`, `>>=`, `->*`
        if i + 2 < len {
            let three = &source[i..i + 3];
            let k3 = match three {
                "..." => Some(TokenKind::Ellipsis),
                "<<=" => Some(TokenKind::ShlEq),
                ">>=" => Some(TokenKind::ShrEq),
                "->*" => Some(TokenKind::ArrowStar),
                _ => None,
            };
            if let Some(k) = k3 {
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
                "++" => Some(TokenKind::PlusPlus),
                "--" => Some(TokenKind::MinusMinus),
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

        let kind = match ch {
            '&' => TokenKind::Amp,
            '|' => TokenKind::Pipe,
            '^' => TokenKind::Caret,
            '!' => TokenKind::Bang,
            '~' => TokenKind::Tilde,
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
            '?' => TokenKind::Question,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            _ => {
                return Err(TranspileError::new(
                    "cpp-lexer",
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
    i += 1;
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
            match bytes[i] as char {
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
        "cpp-lexer",
        "Unterminated string literal",
        Some(start_span),
    ))
}

fn read_char(
    bytes: &[u8],
    i: usize,
    col: usize,
    span: Span,
) -> Result<(char, usize, usize), TranspileError> {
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
        return Ok((c, i + 4, col + 4));
    }
    if i + 2 < len && bytes[i + 2] == b'\'' {
        return Ok((bytes[i + 1] as char, i + 3, col + 3));
    }
    Err(TranspileError::new(
        "cpp-lexer",
        "Invalid character literal",
        Some(span),
    ))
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

    if bytes[i] == b'0' && i + 1 < len && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
        i += 2;
        col += 2;
        while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'\'') {
            if bytes[i] != b'\'' {
                raw.push(bytes[i] as char);
            }
            i += 1;
            col += 1;
        }
        while i < len && (bytes[i] == b'u' || bytes[i] == b'U' || bytes[i] == b'l' || bytes[i] == b'L') {
            i += 1;
            col += 1;
        }
        let val = i64::from_str_radix(&raw, 16).map_err(|_| {
            TranspileError::new("cpp-lexer", format!("Invalid hex literal: {}", raw), Some(span))
        })?;
        return Ok((Token { kind: TokenKind::IntLit(val), span }, i, col));
    }

    while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'\'') {
        if bytes[i] != b'\'' {
            raw.push(bytes[i] as char);
        }
        i += 1;
        col += 1;
    }

    if i < len && bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
        is_float = true;
        raw.push('.');
        i += 1;
        col += 1;
        while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'\'') {
            if bytes[i] != b'\'' {
                raw.push(bytes[i] as char);
            }
            i += 1;
            col += 1;
        }
    }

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
        while i < len && bytes[i].is_ascii_digit() {
            raw.push(bytes[i] as char);
            i += 1;
            col += 1;
        }
    }

    while i < len && matches!(bytes[i], b'u' | b'U' | b'l' | b'L' | b'f' | b'F') {
        if bytes[i] == b'f' || bytes[i] == b'F' {
            is_float = true;
        }
        i += 1;
        col += 1;
    }

    if is_float {
        let val: f64 = raw.parse().map_err(|_| {
            TranspileError::new("cpp-lexer", format!("Invalid float literal: {}", raw), Some(span))
        })?;
        Ok((Token { kind: TokenKind::FloatLit(val), span }, i, col))
    } else {
        let val: i64 = raw.parse().map_err(|_| {
            TranspileError::new("cpp-lexer", format!("Invalid integer literal: {}", raw), Some(span))
        })?;
        Ok((Token { kind: TokenKind::IntLit(val), span }, i, col))
    }
}
