use crate::memory::MemoryBank;
use crate::opcodes::{op_cost, Op};

pub struct Vm {
    pub stack: Vec<i32>,
    pub mem: MemoryBank,
    pub cycles: i32,
}

impl Vm {
    pub fn new() -> Self {
        Vm {
            stack: Vec::new(),
            mem: MemoryBank::new(),
            cycles: 0,
        }
    }

    pub fn exec(&mut self, program: Vec<Op>) -> Result<i32, String> {
        for op in program {
            self.cycles += op_cost(&op);
            match op {
                Op::Push(v) => self.stack.push(v),
                Op::Add => {
                    let b = self.stack.pop().unwrap_or(0);
                    let a = self.stack.pop().unwrap_or(0);
                    self.stack.push(a + b);
                }
                Op::Sub => {
                    let b = self.stack.pop().unwrap_or(0);
                    let a = self.stack.pop().unwrap_or(0);
                    self.stack.push(a - b);
                }
                Op::Mul => {
                    let b = self.stack.pop().unwrap_or(0);
                    let a = self.stack.pop().unwrap_or(0);
                    self.stack.push(a * b);
                }
                Op::Store { slot } => {
                    let v = self.stack.pop().unwrap_or(0);
                    self.mem.write_slot(slot, v);
                }
                Op::Load { slot } => {
                    let v = self.mem.read_slot(&slot)?;
                    self.stack.push(v);
                }
                Op::Halt => break,
            }
        }
        Ok(self.stack.pop().unwrap_or(0))
    }
}
