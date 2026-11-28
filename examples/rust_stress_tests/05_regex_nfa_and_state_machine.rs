use std::collections::BTreeMap;

enum Atom {
    Literal(char),
    Any,
    Range(char, char),
}

enum Quant {
    One,
    Star,
    Plus,
    Opt,
}

struct TokenPat {
    atom: Atom,
    quant: Quant,
}

fn compile_regex(pat: &String) -> Result<Vec<TokenPat>, String> {
    let bytes: Vec<u8> = pat.as_bytes().to_vec();
    let mut tokens: Vec<TokenPat> = Vec::new();
    let mut i: usize = 0;
    while i < bytes.len() {
        let ch: char = bytes[i] as char;
        let atom: Atom;
        if ch == '.' {
            i += 1;
            atom = Atom::Any;
        } else if ch == '[' {
            if i + 4 >= bytes.len() || (bytes[i + 2] as char) != '-' || (bytes[i + 4] as char) != ']' {
                return Err(String::from("bad_char_class"));
            }
            let lo: char = bytes[i + 1] as char;
            let hi: char = bytes[i + 3] as char;
            i += 5;
            atom = Atom::Range(lo, hi);
        } else {
            i += 1;
            atom = Atom::Literal(ch);
        }

        let quant: Quant = if i < bytes.len() {
            let q: char = bytes[i] as char;
            if q == '*' {
                i += 1;
                Quant::Star
            } else if q == '+' {
                i += 1;
                Quant::Plus
            } else if q == '?' {
                i += 1;
                Quant::Opt
            } else {
                Quant::One
            }
        } else {
            Quant::One
        };
        tokens.push(TokenPat { atom, quant });
    }
    Ok(tokens)
}

fn atom_matches(atom: &Atom, c: char) -> bool {
    match atom {
        Atom::Any => true,
        Atom::Literal(expected) => c == *expected,
        Atom::Range(lo, hi) => c >= *lo && c <= *hi,
    }
}

fn match_here(
    toks: &Vec<TokenPat>,
    ti: usize,
    text: &Vec<u8>,
    si: usize,
    memo: &mut BTreeMap<(usize, usize), bool>,
) -> bool {
    if let Some(cached) = memo.get(&(ti, si)) {
        return *cached;
    }
    let ans: bool = if ti == toks.len() {
        si == text.len()
    } else {
        let t: &TokenPat = &toks[ti];
        match t.quant {
            Quant::One => {
                si < text.len()
                    && atom_matches(&t.atom, text[si] as char)
                    && match_here(toks, ti + 1, text, si + 1, memo)
            }
            Quant::Opt => {
                match_here(toks, ti + 1, text, si, memo)
                    || (si < text.len()
                        && atom_matches(&t.atom, text[si] as char)
                        && match_here(toks, ti + 1, text, si + 1, memo))
            }
            Quant::Star => {
                match_here(toks, ti + 1, text, si, memo)
                    || (si < text.len()
                        && atom_matches(&t.atom, text[si] as char)
                        && match_here(toks, ti, text, si + 1, memo))
            }
            Quant::Plus => {
                si < text.len()
                    && atom_matches(&t.atom, text[si] as char)
                    && (match_here(toks, ti + 1, text, si + 1, memo)
                        || match_here(toks, ti, text, si + 1, memo))
            }
        }
    };
    memo.insert((ti, si), ans);
    ans
}

fn regex_full_match(pat: &String, text: &String) -> Result<bool, String> {
    let toks: Vec<TokenPat> = compile_regex(pat)?;
    let bytes: Vec<u8> = text.as_bytes().to_vec();
    let mut memo: BTreeMap<(usize, usize), bool> = BTreeMap::new();
    Ok(match_here(&toks, 0, &bytes, 0, &mut memo))
}

fn run_fsm(events: &Vec<i32>) -> i32 {
    let mut state: i32 = 0;
    for &ev in events {
        state = match state {
            0 if ev == 1 => 1,
            1 if ev == 2 => 2,
            2 if ev == 3 => 3,
            s if ev == 0 => 0,
            s => s,
        };
    }
    state
}

fn main() {
    let cases: Vec<(String, String)> = vec![
        (String::from("[a-z]+_[0-9]*"), String::from("oxide_2026")),
        (String::from("[a-z]+_[0-9]*"), String::from("_2026")),
        (String::from("ab?c+.*z"), String::from("accc_xyz")),
        (String::from("ab?c+.*z"), String::from("ab_xyz")),
        (String::from("[bad"), String::from("test")),
    ];

    for (pat, txt) in &cases {
        match regex_full_match(pat, txt) {
            Ok(m) => println!("re({}, {}) = {}", pat, txt, m),
            Err(e) => println!("re({}, {}) = ERR({})", pat, txt, e),
        }
    }

    let evs: Vec<i32> = vec![1, 9, 2, 0, 1, 2, 3];
    println!("fsm_state={}", run_fsm(&evs));
}
