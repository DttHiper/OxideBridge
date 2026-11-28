use std::collections::HashMap;

enum BinKind {
    Add,
    Sub,
    Mul,
    Div,
}

enum Expr {
    Num(i64),
    Var(String),
    Neg(Box<Expr>),
    Bin {
        op: BinKind,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Let {
        name: String,
        val: Box<Expr>,
        body: Box<Expr>,
    },
}

struct Lexer {
    chars: Vec<u8>,
    pos: usize,
}

impl Lexer {
    fn new(src: &String) -> Self {
        Self {
            chars: src.as_bytes().to_vec(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && (self.chars[self.pos] as char).is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        if self.pos < self.chars.len() {
            Some(self.chars[self.pos] as char)
        } else {
            None
        }
    }

    fn bump(&mut self) -> Option<char> {
        self.skip_ws();
        if self.pos < self.chars.len() {
            let c: char = self.chars[self.pos] as char;
            self.pos += 1;
            Some(c)
        } else {
            None
        }
    }

    fn read_ident(&mut self) -> String {
        self.skip_ws();
        let mut s: String = String::new();
        while self.pos < self.chars.len() {
            let c: char = self.chars[self.pos] as char;
            if c.is_ascii_alphanumeric() || c == '_' {
                s.push_str(&c.to_string());
                self.pos += 1;
            } else {
                break;
            }
        }
        s
    }

    fn read_int(&mut self) -> i64 {
        self.skip_ws();
        let mut v: i64 = 0;
        while self.pos < self.chars.len() {
            let c: char = self.chars[self.pos] as char;
            if c.is_ascii_digit() {
                v = v * 10 + ((c as i64) - ('0' as i64));
                self.pos += 1;
            } else {
                break;
            }
        }
        v
    }
}

fn parse_expr(lex: &mut Lexer) -> Result<Expr, String> {
    if let Some(c) = lex.peek() {
        if c == 'l' {
            let saved: usize = lex.pos;
            let kw: String = lex.read_ident();
            if kw == "let" {
                let name: String = lex.read_ident();
                if lex.bump() != Some('=') {
                    return Err(String::from("expected '='"));
                }
                let val: Expr = parse_expr(lex)?;
                let in_kw: String = lex.read_ident();
                if in_kw != "in" {
                    return Err(String::from("expected 'in'"));
                }
                let body: Expr = parse_expr(lex)?;
                return Ok(Expr::Let {
                    name,
                    val: Box::new(val),
                    body: Box::new(body),
                });
            }
            lex.pos = saved;
        }
    }
    parse_add(lex)
}

fn parse_add(lex: &mut Lexer) -> Result<Expr, String> {
    let mut left: Expr = parse_mul(lex)?;
    while let Some(op_c) = lex.peek() {
        if op_c == '+' || op_c == '-' {
            lex.bump();
            let right: Expr = parse_mul(lex)?;
            let op: BinKind = if op_c == '+' { BinKind::Add } else { BinKind::Sub };
            left = Expr::Bin {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        } else {
            break;
        }
    }
    Ok(left)
}

fn parse_mul(lex: &mut Lexer) -> Result<Expr, String> {
    let mut left: Expr = parse_unary(lex)?;
    while let Some(op_c) = lex.peek() {
        if op_c == '*' || op_c == '/' {
            lex.bump();
            let right: Expr = parse_unary(lex)?;
            let op: BinKind = if op_c == '*' { BinKind::Mul } else { BinKind::Div };
            left = Expr::Bin {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        } else {
            break;
        }
    }
    Ok(left)
}

fn parse_unary(lex: &mut Lexer) -> Result<Expr, String> {
    if lex.peek() == Some('-') {
        lex.bump();
        let inner: Expr = parse_unary(lex)?;
        return Ok(Expr::Neg(Box::new(inner)));
    }
    parse_primary(lex)
}

fn parse_primary(lex: &mut Lexer) -> Result<Expr, String> {
    match lex.peek() {
        Some(c) if c.is_ascii_digit() => Ok(Expr::Num(lex.read_int())),
        Some(c) if c.is_ascii_alphabetic() => Ok(Expr::Var(lex.read_ident())),
        Some(c) if c == '(' => {
            lex.bump();
            let inner: Expr = parse_expr(lex)?;
            if lex.bump() != Some(')') {
                return Err(String::from("missing ')'"));
            }
            Ok(inner)
        }
        Some(c) => Err(format!("unexpected '{}'", c)),
        None => Err(String::from("unexpected eof")),
    }
}

fn fold_constants(e: Expr) -> Expr {
    match e {
        Expr::Neg(inner) => {
            let fi: Expr = fold_constants(*inner);
            match fi {
                Expr::Num(n) => Expr::Num(-n),
                other => Expr::Neg(Box::new(other)),
            }
        }
        Expr::Bin { op, left, right } => {
            let fl: Expr = fold_constants(*left);
            let fr: Expr = fold_constants(*right);
            if let Expr::Num(a) = fl {
                if let Expr::Num(b) = fr {
                    match op {
                        BinKind::Add => return Expr::Num(a + b),
                        BinKind::Sub => return Expr::Num(a - b),
                        BinKind::Mul => return Expr::Num(a * b),
                        BinKind::Div if b != 0 => return Expr::Num(a / b),
                        _ => {}
                    }
                }
            }
            Expr::Bin {
                op,
                left: Box::new(fl),
                right: Box::new(fr),
            }
        }
        Expr::Let { name, val, body } => Expr::Let {
            name,
            val: Box::new(fold_constants(*val)),
            body: Box::new(fold_constants(*body)),
        },
        other => other,
    }
}

fn eval_expr(e: &Expr, env: &mut HashMap<String, i64>) -> Result<i64, String> {
    match e {
        Expr::Num(n) => Ok(*n),
        Expr::Var(name) => match env.get(name) {
            Some(v) => Ok(*v),
            None => Err(format!("unbound:{}", name)),
        },
        Expr::Neg(inner) => Ok(-eval_expr(inner, env)?),
        Expr::Bin { op, left, right } => {
            let lv: i64 = eval_expr(left, env)?;
            let rv: i64 = eval_expr(right, env)?;
            match op {
                BinKind::Add => Ok(lv + rv),
                BinKind::Sub => Ok(lv - rv),
                BinKind::Mul => Ok(lv * rv),
                BinKind::Div => {
                    if rv == 0 {
                        Err(String::from("div_zero"))
                    } else {
                        Ok(lv / rv)
                    }
                }
            }
        }
        Expr::Let { name, val, body } => {
            let v: i64 = eval_expr(val, env)?;
            let prev: Option<i64> = env.get(name).copied();
            env.insert(name.clone(), v);
            let res: Result<i64, String> = eval_expr(body, env);
            if let Some(old) = prev {
                env.insert(name.clone(), old);
            } else {
                env.remove(name);
            }
            res
        }
    }
}

fn format_ast(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(s) => s.clone(),
        Expr::Neg(i) => format!("(-{})", format_ast(i)),
        Expr::Bin { op, left, right } => {
            let sym: &str = match op {
                BinKind::Add => "+",
                BinKind::Sub => "-",
                BinKind::Mul => "*",
                BinKind::Div => "/",
            };
            format!("({} {} {})", format_ast(left), sym, format_ast(right))
        }
        Expr::Let { name, val, body } => {
            format!("(let {} = {} in {})", name, format_ast(val), format_ast(body))
        }
    }
}

fn main() {
    let programs: Vec<String> = vec![
        String::from("let x = 2 + 3 * 4 in let y = x - 5 in (x + y) * -(2 - 5)"),
        String::from("let a = 100 / (5 * 2) in let a = a + 7 in a * 3"),
        String::from("10 / (3 - 3)"),
        String::from("let z = 1 in z + missing_var"),
    ];

    for src in &programs {
        let mut lex: Lexer = Lexer::new(src);
        match parse_expr(&mut lex) {
            Ok(ast) => {
                let folded: Expr = fold_constants(ast);
                let mut env: HashMap<String, i64> = HashMap::new();
                let pretty: String = format_ast(&folded);
                match eval_expr(&folded, &mut env) {
                    Ok(v) => println!("OK {} => {}", pretty, v),
                    Err(e) => println!("ERR {} => {}", pretty, e),
                }
            }
            Err(e) => println!("PARSE_ERR {}", e),
        }
    }
}
