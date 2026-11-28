use crate::diagnostics::{Span, TranspileError};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    IntLit(i64),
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
    Shl,
    Shr,

    // Single-char operators & punctuation
    Amp,
    Pipe,
    Caret,
    Bang,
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
            i += 1;
            col += 1;
            if i < len && bytes[i] == b'!' {
                i += 1;
                col += 1;
            }
            if i < len && bytes[i] == b'[' {
                let mut depth = 1usize;
                i += 1;
                col += 1;
                while i < len && depth > 0 {
                    if bytes[i] == b'[' {
                        depth += 1;
                    } else if bytes[i] == b']' {
                        depth -= 1;
                    } else if bytes[i] == b'\n' {
                        line += 1;
                        col = 0;
                    }
                    i += 1;
                    col += 1;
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
                "ref" => TokenKind::KwRef,
                _ => TokenKind::Ident(word.to_string()),
            };
            tokens.push(Token { kind, span });
            continue;
        }

        // 3-char operators
        if i + 2 < len && &source[i..i + 3] == "..=" {
            tokens.push(Token {
                kind: TokenKind::DotDotEq,
                span,
            });
            i += 3;
            col += 3;
            continue;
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
        // Skip optional type suffix like u32, i64, usize
        while i < len && bytes[i].is_ascii_alphanumeric() {
            i += 1;
            col += 1;
        }
        let radix = match base_ch {
            'x' => 16,
            'b' => 2,
            _ => 8,
        };
        let val = i64::from_str_radix(&raw, radix).map_err(|_| {
            TranspileError::new("rust-lexer", format!("Invalid integer literal: {}", raw), Some(span))
        })?;
        return Ok((Token { kind: TokenKind::IntLit(val), span }, i, col));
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
    if i < len && bytes[i].is_ascii_alphabetic() {
        while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
            i += 1;
            col += 1;
        }
        let suffix = std::str::from_utf8(&bytes[suffix_start..i]).unwrap_or("");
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
        let val: i64 = raw.parse().map_err(|_| {
            TranspileError::new("rust-lexer", format!("Invalid integer literal: {}", raw), Some(span))
        })?;
        Ok((Token { kind: TokenKind::IntLit(val), span }, i, col))
    }
}
