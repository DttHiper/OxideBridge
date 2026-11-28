struct Node {
    key: i32,
    height: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn node_height(n: &Option<Box<Node>>) -> i32 {
    match n {
        Some(b) => b.height,
        None => 0,
    }
}

fn make_node(key: i32, left: Option<Box<Node>>, right: Option<Box<Node>>) -> Box<Node> {
    let h: i32 = 1 + node_height(&left).max(node_height(&right));
    Box::new(Node {
        key,
        height: h,
        left,
        right,
    })
}

fn balance_factor(n: &Node) -> i32 {
    node_height(&n.left) - node_height(&n.right)
}

fn rotate_right(y: Box<Node>) -> Box<Node> {
    let x: Box<Node> = y.left.unwrap();
    let t2: Option<Box<Node>> = x.right;
    let new_y: Box<Node> = make_node(y.key, t2, y.right);
    make_node(x.key, x.left, Some(new_y))
}

fn rotate_left(x: Box<Node>) -> Box<Node> {
    let y: Box<Node> = x.right.unwrap();
    let t2: Option<Box<Node>> = y.left;
    let new_x: Box<Node> = make_node(x.key, x.left, t2);
    make_node(y.key, Some(new_x), y.right)
}

fn rebalance(n: Box<Node>) -> Box<Node> {
    let bf: i32 = balance_factor(&n);
    if bf > 1 {
        let left_node: Box<Node> = n.left.unwrap();
        if balance_factor(&left_node) < 0 {
            let rot_l: Box<Node> = rotate_left(left_node);
            return rotate_right(make_node(n.key, Some(rot_l), n.right));
        }
        return rotate_right(make_node(n.key, Some(left_node), n.right));
    }
    if bf < -1 {
        let right_node: Box<Node> = n.right.unwrap();
        if balance_factor(&right_node) > 0 {
            let rot_r: Box<Node> = rotate_right(right_node);
            return rotate_left(make_node(n.key, n.left, Some(rot_r)));
        }
        return rotate_left(make_node(n.key, n.left, Some(right_node)));
    }
    n
}

fn avl_insert(root: Option<Box<Node>>, key: i32) -> Option<Box<Node>> {
    match root {
        None => Some(make_node(key, None, None)),
        Some(n) => {
            if key < n.key {
                let nl: Option<Box<Node>> = avl_insert(n.left, key);
                Some(rebalance(make_node(n.key, nl, n.right)))
            } else if key > n.key {
                let nr: Option<Box<Node>> = avl_insert(n.right, key);
                Some(rebalance(make_node(n.key, n.left, nr)))
            } else {
                Some(n)
            }
        }
    }
}

fn avl_contains(root: &Option<Box<Node>>, key: i32) -> bool {
    match root {
        None => false,
        Some(n) => {
            if key < n.key {
                avl_contains(&n.left, key)
            } else if key > n.key {
                avl_contains(&n.right, key)
            } else {
                true
            }
        }
    }
}

fn avl_inorder(root: &Option<Box<Node>>, out: &mut Vec<i32>) {
    if let Some(n) = root {
        avl_inorder(&n.left, out);
        out.push(n.key);
        avl_inorder(&n.right, out);
    }
}

fn avl_range_sum(root: &Option<Box<Node>>, lo: i32, hi: i32) -> i32 {
    match root {
        None => 0,
        Some(n) => {
            let mut sum: i32 = 0;
            if n.key > lo {
                sum += avl_range_sum(&n.left, lo, hi);
            }
            if n.key >= lo && n.key <= hi {
                sum += n.key;
            }
            if n.key < hi {
                sum += avl_range_sum(&n.right, lo, hi);
            }
            sum
        }
    }
}

fn is_balanced(root: &Option<Box<Node>>) -> bool {
    match root {
        None => true,
        Some(n) => {
            let bf: i32 = balance_factor(n);
            bf >= -1 && bf <= 1 && is_balanced(&n.left) && is_balanced(&n.right)
        }
    }
}

fn main() {
    let mut tree: Option<Box<Node>> = None;
    let keys: Vec<i32> = vec![30, 20, 40, 10, 25, 35, 50, 5, 15, 27, 26, 1, 2, 3, 45];
    for &k in &keys {
        tree = avl_insert(tree, k);
    }

    let mut sorted: Vec<i32> = Vec::new();
    avl_inorder(&tree, &mut sorted);
    println!(
        "height={} balanced={} count={}",
        node_height(&tree),
        is_balanced(&tree),
        sorted.len()
    );
    println!("inorder={:?}", sorted);
    println!(
        "has26={} has99={} range_sum={}",
        avl_contains(&tree, 26),
        avl_contains(&tree, 99),
        avl_range_sum(&tree, 15, 35)
    );
}
