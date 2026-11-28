fn fib_iter(n: i32) -> i64 {
    if n <= 1 {
        return n as i64;
    }
    let mut a: i64 = 0;
    let mut b: i64 = 1;
    for _i in 2..=n {
        let next: i64 = a + b;
        a = b;
        b = next;
    }
    b
}

fn fib_rec(n: i32) -> i64 {
    if n <= 1 {
        return n as i64;
    }
    fib_rec(n - 1) + fib_rec(n - 2)
}

fn is_prime(n: i32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d: i32 = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn classify_score(score: i32) {
    match score {
        90..=100 => println!("Score {}: A", score),
        80..=89 => println!("Score {}: B", score),
        70..=79 => println!("Score {}: C", score),
        _ => println!("Score {}: F", score),
    }
}

fn main() {
    println!("fib_iter(12) = {}", fib_iter(12));
    println!("fib_rec(12) = {}", fib_rec(12));

    let mut prime_count: i32 = 0;
    for n in 1..=30 {
        if is_prime(n) {
            prime_count += 1;
        }
    }
    println!("primes <= 30: {}", prime_count);

    let mut idx: i32 = 0;
    let mut odd_sum: i32 = 0;
    loop {
        idx += 1;
        if idx > 10 {
            break;
        }
        if idx % 2 == 0 {
            continue;
        }
        odd_sum += idx;
    }
    println!("odd_sum(1..=10) = {}", odd_sum);

    classify_score(95);
    classify_score(83);
    classify_score(71);
    classify_score(50);
}
