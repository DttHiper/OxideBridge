use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashSet, VecDeque};

fn sliding_window_max(nums: &Vec<i32>, k: usize) -> Vec<i32> {
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut res: Vec<i32> = Vec::new();
    for i in 0..nums.len() {
        while let Some(front) = dq.front() {
            if i >= k && *front <= i - k {
                dq.pop_front();
            } else {
                break;
            }
        }
        while let Some(back) = dq.back() {
            if nums[*back] <= nums[i] {
                dq.pop_back();
            } else {
                break;
            }
        }
        dq.push_back(i);
        if i + 1 >= k {
            if let Some(front) = dq.front() {
                res.push(nums[*front]);
            }
        }
    }
    res
}

fn main() {
    let mut ordered: BTreeSet<i32> = BTreeSet::new();
    let inputs: Vec<i32> = vec![40, 10, 30, 20, 10, 50, 30, 25];
    for &x in &inputs {
        ordered.insert(x);
    }
    ordered.remove(&20);
    println!("btree len={} has25={} has20={}", ordered.len(), ordered.contains(&25), ordered.contains(&20));
    for v in &ordered {
        print!("{} ", v);
    }
    println!();

    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(String::from("alpha"));
    seen.insert(String::from("beta"));
    let dup_added: bool = seen.insert(String::from("alpha"));
    println!("hash len={} dup={} has_beta={}", seen.len(), dup_added, seen.contains("beta"));

    let stream: Vec<i32> = vec![1, 3, -1, -3, 5, 3, 6, 7];
    let win: Vec<i32> = sliding_window_max(&stream, 3);
    println!("sw_max={:?}", win);

    let mut heap: BinaryHeap<i32> = BinaryHeap::new();
    for &x in &inputs {
        heap.push(x);
    }
    let mut top3: Vec<i32> = Vec::new();
    for _ in 0..3 {
        if let Some(top) = heap.pop() {
            top3.push(top);
        }
    }
    println!("top3={:?} peek={}", top3, *heap.peek().unwrap_or(&-1));

    let mut freq: BTreeMap<i32, i32> = BTreeMap::new();
    for &x in &inputs {
        let cur: i32 = *freq.get(&x).unwrap_or(&0);
        freq.insert(x, cur + 1);
    }
    for (k, v) in &freq {
        println!("freq[{}]={}", k, v);
    }
}
