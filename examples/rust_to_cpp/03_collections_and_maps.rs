use std::collections::HashMap;

fn main() {
    let mut nums: Vec<i32> = vec![42, 7, 19, 3, 25, 11];
    nums.push(99);
    let popped: Option<i32> = nums.pop();
    if let Some(val) = popped {
        println!("popped = {}", val);
    }

    nums.sort();
    println!("sorted len = {}, first = {}, last = {}", nums.len(), nums[0], nums[nums.len() - 1]);

    nums.reverse();
    println!("reversed first = {}", nums[0]);

    let mut greeting: String = String::from("Oxide");
    greeting.push_str("Bridge");
    println!("greeting = {}, has_Oxide = {}", greeting, greeting.contains("Oxide"));

    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("alice"), 95);
    scores.insert(String::from("bob"), 82);
    scores.insert(String::from("carol"), 91);

    let keys: Vec<String> = vec![
        String::from("alice"),
        String::from("bob"),
        String::from("carol"),
        String::from("dave"),
    ];
    for k in &keys {
        if let Some(v) = scores.get(k) {
            println!("score[{}] = {}", k, v);
        } else {
            println!("score[{}] = missing", k);
        }
    }
}
