fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn circle_area(radius: f64) -> f64 {
    std::f64::consts::PI * radius * radius
}

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    let x: i32 = 15;
    let y: i32 = 27;
    let sum: i32 = add(x, y);
    let diff: i32 = y - x;
    let prod: i32 = x * 3;
    let quot: f64 = (y as f64) / (x as f64);

    println!("sum = {}", sum);
    println!("diff = {}", diff);
    println!("prod = {}", prod);
    println!("quot = {:.2}", quot);
    println!("area(5.0) = {:.4}", circle_area(5.0));
    println!("is_even(42) = {}", is_even(sum));
    println!("is_even(15) = {}", is_even(x));
}
