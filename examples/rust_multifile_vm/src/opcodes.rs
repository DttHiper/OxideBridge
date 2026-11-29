#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Push(i32),
    Add,
    Sub,
    Mul,
    Store { slot: String },
    Load { slot: String },
    Halt,
}

fn helper(x: i32) -> i32 {
    x + 1
}

pub fn op_cost(op: &Op) -> i32 {
    match op {
        Op::Push(_) => helper(0),
        Op::Add | Op::Sub => helper(1),
        Op::Mul => helper(2),
        Op::Store { .. } | Op::Load { .. } => helper(3),
        Op::Halt => 0,
    }
}
