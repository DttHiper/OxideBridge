mod opcodes;
mod memory;
mod vm;

use opcodes::Op;
use vm::Vm;

fn main() {
    let mut machine = Vm::new();
    let prog = vec![
        Op::Push(6),
        Op::Push(7),
        Op::Mul,
        Op::Store {
            slot: "class".to_string(),
        },
        Op::Load {
            slot: "class".to_string(),
        },
        Op::Push(15),
        Op::Add,
        Op::Halt,
    ];
    match machine.exec(prog) {
        Ok(res) => println!(
            "vm_result={} cycles={} mem_chk={}",
            res,
            machine.cycles,
            machine.mem.checksum()
        ),
        Err(e) => println!("vm_err={}", e),
    }

    let bad_prog = vec![Op::Load {
        slot: "template".to_string(),
    }];
    match machine.exec(bad_prog) {
        Ok(v) => println!("unexpected={}", v),
        Err(e) => println!("caught_err={}", e),
    }
}
