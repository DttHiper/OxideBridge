fn check_positive(n: i32) -> Result<i32, String> {
    if n <= 0 {
        return Err(String::from("must be positive"));
    }
    Ok(n * 2)
}

fn compute_score(n: i32) -> Result<i32, String> {
    let doubled: i32 = check_positive(n)?;
    Ok(doubled + 10)
}

fn main() {
    for x in [-3, 0, 5] {
        match compute_score(x) {
            Ok(v) => println!("OK: {}", v),
            Err(e) => println!("ERR: {}", e),
        }
    }
}
