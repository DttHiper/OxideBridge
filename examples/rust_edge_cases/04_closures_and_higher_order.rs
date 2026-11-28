fn apply_fold(nums: &Vec<i32>, init: i32, f: fn(i32, i32) -> i32) -> i32 {
    let mut acc: i32 = init;
    for &x in nums {
        acc = f(acc, x);
    }
    acc
}

fn add_op(a: i32, b: i32) -> i32 {
    a + b
}

fn xor_mix(a: i32, b: i32) -> i32 {
    (a * 31) ^ b
}

struct Task {
    name: String,
    priority: i32,
    cost: i32,
}

fn main() {
    let nums: Vec<i32> = vec![12, 5, 19, 3, 28, 7, 14, 2];
    println!(
        "fold_sum={} fold_mix={}",
        apply_fold(&nums, 0, add_op),
        apply_fold(&nums, 1, xor_mix)
    );

    let mut sorted: Vec<i32> = nums.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    sorted.retain(|x| *x >= 5);
    println!("filtered_desc={:?}", sorted);

    let mut rev_vals: Vec<i32> = Vec::new();
    for i in (0..sorted.len()).rev() {
        rev_vals.push(sorted[i]);
    }
    println!("rev_vals={:?}", rev_vals);

    for (idx, val) in rev_vals.iter().enumerate() {
        println!("enum[{}]={}", idx, val);
    }

    let mut tasks: Vec<Task> = vec![
        Task { name: String::from("io"), priority: 2, cost: 40 },
        Task { name: String::from("gc"), priority: 5, cost: 10 },
        Task { name: String::from("net"), priority: 5, cost: 5 },
        Task { name: String::from("ui"), priority: 1, cost: 20 },
    ];
    tasks.sort_by_key(|t| t.priority * 1000 - t.cost);
    for t in &tasks {
        println!("task {} p={} c={}", t.name, t.priority, t.cost);
    }

    let factor: i32 = 3;
    let scale = move |v: i32| -> i32 {
        let bonus: i32 = 7;
        v * factor + bonus
    };
    println!("closure={} {}", scale(10), scale(25));
}
