#[derive(PartialEq)]
enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

impl Priority {
    fn weight(&self) -> i32 {
        match self {
            Priority::Low => 1,
            Priority::Medium => 3,
            Priority::High => 7,
            Priority::Critical => 15,
        }
    }

    fn is_urgent(&self) -> bool {
        match self {
            Priority::High | Priority::Critical => true,
            _ => false,
        }
    }
}

enum Command {
    Noop,
    Move { dx: i32, dy: i32, sprint: bool },
    Resize(i32, i32),
    Log { level: Priority, msg: String },
}

impl Command {
    fn describe(&self) -> String {
        match self {
            Command::Noop => String::from("noop"),
            Command::Move { dx, dy, sprint } if *sprint => {
                format!("sprint({}, {})", dx * 2, dy * 2)
            }
            Command::Move { dx, dy, sprint: s } => {
                format!("walk({}, {}, {})", dx, dy, s)
            }
            Command::Resize(w, h) if *w == *h => format!("square({})", w),
            Command::Resize(w, h) => format!("rect({}x{})", w, h),
            Command::Log { level, msg } => {
                format!("log[w={},urg={}]:{}", level.weight(), level.is_urgent(), msg)
            }
        }
    }
}

fn main() {
    let cmds: Vec<Command> = vec![
        Command::Noop,
        Command::Move { dx: 3, dy: -2, sprint: true },
        Command::Move { dx: 1, dy: 4, sprint: false },
        Command::Resize(16, 16),
        Command::Resize(1920, 1080),
        Command::Log {
            level: Priority::Critical,
            msg: String::from("core_overheat"),
        },
        Command::Log {
            level: Priority::Low,
            msg: String::from("idle"),
        },
    ];

    let mut total_weight: i32 = 0;
    for c in &cmds {
        println!("{}", c.describe());
        if let Command::Log { level, .. } = c {
            total_weight += level.weight();
        }
    }
    let p_a: Priority = Priority::High;
    let p_b: Priority = Priority::High;
    println!("eq={} total_log_w={}", p_a == p_b, total_weight);
}
