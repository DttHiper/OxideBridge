fn classify_char(c: char) -> String {
    match c {
        'a'..='z' => String::from("lower"),
        'A'..='Z' => String::from("upper"),
        '0'..='9' => String::from("digit"),
        '+' | '-' | '*' | '/' => String::from("op"),
        _ => String::from("other"),
    }
}

fn score_band(x: i32, bonus: bool) -> String {
    let label: String = match x {
        -100..=-1 => String::from("negative"),
        0 => String::from("zero"),
        n if n > 0 && n <= 10 && bonus => String::from("small_bonus"),
        1..=10 => String::from("small"),
        n if n > 10 && n % 2 == 0 => String::from("even_big"),
        other => format!("odd_big({})", other),
    };
    label
}

fn eval_nested(opt: Option<i32>, tag: i32) -> i32 {
    let base: i32 = if tag < 0 {
        -10
    } else if tag == 0 {
        0
    } else {
        tag * 3
    };

    match opt {
        Some(v) if v > 50 => match v % 3 {
            0 => base + v,
            1 | 2 => base + v / 2,
            _ => base,
        },
        Some(v) => base + v,
        None => base - 1,
    }
}

fn tuple_stats(a: i32, b: i32, c: i32) -> (i32, i32, i32) {
    let lo: i32 = a.min(b).min(c);
    let hi: i32 = a.max(b).max(c);
    let sum: i32 = a + b + c;
    (lo, hi, sum)
}

fn main() {
    let chars: Vec<char> = vec!['g', 'Z', '7', '*', '!'];
    for &ch in &chars {
        println!("char {} -> {}", ch, classify_char(ch));
    }

    let vals: Vec<i32> = vec![-42, 0, 5, 18, 27];
    for &v in &vals {
        println!("band({}) -> {} | {}", v, score_band(v, true), score_band(v, false));
    }

    println!(
        "nested: {} {} {} {}",
        eval_nested(Some(60), 2),
        eval_nested(Some(55), 1),
        eval_nested(Some(12), -1),
        eval_nested(None, 0)
    );

    let stats: (i32, i32, i32) = tuple_stats(19, -3, 44);
    let (mn, mx, sm) = stats;
    println!("tuple: lo={} hi={} sum={} | idx=({}, {}, {})", mn, mx, sm, stats.0, stats.1, stats.2);
}
