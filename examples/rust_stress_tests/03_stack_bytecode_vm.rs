enum Op {
    Push(i64),
    Pop,
    Dup,
    Swap,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Load(usize),
    Store(usize),
    Jmp(usize),
    Jz(usize),
    Call { addr: usize, arity: usize },
    Ret,
    Emit,
    Halt,
}

struct Frame {
    ret_pc: usize,
    base_local: usize,
}

struct Vm {
    stack: Vec<i64>,
    locals: Vec<i64>,
    frames: Vec<Frame>,
    output: Vec<i64>,
}

impl Vm {
    fn new(num_locals: usize) -> Self {
        Self {
            stack: Vec::new(),
            locals: vec![0; num_locals],
            frames: Vec::new(),
            output: Vec::new(),
        }
    }

    fn pop_val(&mut self) -> Result<i64, String> {
        match self.stack.pop() {
            Some(v) => Ok(v),
            None => Err(String::from("stack_underflow")),
        }
    }

    fn run(&mut self, code: &Vec<Op>, max_steps: usize) -> Result<Vec<i64>, String> {
        let mut pc: usize = 0;
        let mut steps: usize = 0;
        while pc < code.len() {
            steps += 1;
            if steps > max_steps {
                return Err(String::from("step_limit_exceeded"));
            }
            match &code[pc] {
                Op::Push(v) => {
                    self.stack.push(*v);
                    pc += 1;
                }
                Op::Pop => {
                    self.pop_val()?;
                    pc += 1;
                }
                Op::Dup => {
                    let v: i64 = self.pop_val()?;
                    self.stack.push(v);
                    self.stack.push(v);
                    pc += 1;
                }
                Op::Swap => {
                    let b: i64 = self.pop_val()?;
                    let a: i64 = self.pop_val()?;
                    self.stack.push(b);
                    self.stack.push(a);
                    pc += 1;
                }
                Op::Add => {
                    let b: i64 = self.pop_val()?;
                    let a: i64 = self.pop_val()?;
                    self.stack.push(a + b);
                    pc += 1;
                }
                Op::Sub => {
                    let b: i64 = self.pop_val()?;
                    let a: i64 = self.pop_val()?;
                    self.stack.push(a - b);
                    pc += 1;
                }
                Op::Mul => {
                    let b: i64 = self.pop_val()?;
                    let a: i64 = self.pop_val()?;
                    self.stack.push(a * b);
                    pc += 1;
                }
                Op::Div => {
                    let b: i64 = self.pop_val()?;
                    let a: i64 = self.pop_val()?;
                    if b == 0 {
                        return Err(String::from("div_by_zero"));
                    }
                    self.stack.push(a / b);
                    pc += 1;
                }
                Op::Mod => {
                    let b: i64 = self.pop_val()?;
                    let a: i64 = self.pop_val()?;
                    if b == 0 {
                        return Err(String::from("mod_by_zero"));
                    }
                    self.stack.push(a % b);
                    pc += 1;
                }
                Op::Load(idx) => {
                    let base: usize = match self.frames.last() {
                        Some(f) => f.base_local,
                        None => 0,
                    };
                    self.stack.push(self.locals[base + *idx]);
                    pc += 1;
                }
                Op::Store(idx) => {
                    let v: i64 = self.pop_val()?;
                    let base: usize = match self.frames.last() {
                        Some(f) => f.base_local,
                        None => 0,
                    };
                    self.locals[base + *idx] = v;
                    pc += 1;
                }
                Op::Jmp(target) => {
                    pc = *target;
                }
                Op::Jz(target) => {
                    let v: i64 = self.pop_val()?;
                    if v == 0 {
                        pc = *target;
                    } else {
                        pc += 1;
                    }
                }
                Op::Call { addr, arity } => {
                    let base: usize = self.frames.len() * 4;
                    let mut i: usize = *arity;
                    while i > 0 {
                        i -= 1;
                        let arg: i64 = self.pop_val()?;
                        self.locals[base + i] = arg;
                    }
                    self.frames.push(Frame {
                        ret_pc: pc + 1,
                        base_local: base,
                    });
                    pc = *addr;
                }
                Op::Ret => {
                    if let Some(f) = self.frames.pop() {
                        pc = f.ret_pc;
                    } else {
                        return Err(String::from("call_stack_underflow"));
                    }
                }
                Op::Emit => {
                    let v: i64 = self.pop_val()?;
                    self.output.push(v);
                    pc += 1;
                }
                Op::Halt => {
                    break;
                }
            }
        }
        Ok(self.output.clone())
    }
}

fn main() {
    // Program 1: iterative fib(12) + gcd(1071, 462)
    let prog: Vec<Op> = vec![
        // 0: call fib(12) at 6
        Op::Push(12),
        Op::Call { addr: 6, arity: 1 },
        Op::Emit,
        // 3: call gcd(1071, 462) at 27
        Op::Push(1071),
        Op::Push(462),
        Op::Call { addr: 28, arity: 2 },
        Op::Emit,
        Op::Halt,
    ];
    // Wait: let's keep jump/call indices exact by building clearly:
    let mut code: Vec<Op> = Vec::new();
    // 0..=6: main
    code.push(Op::Push(12));                    // 0
    code.push(Op::Call { addr: 7, arity: 1 });  // 1
    code.push(Op::Emit);                        // 2
    code.push(Op::Push(1071));                  // 3
    code.push(Op::Push(462));                   // 4
    code.push(Op::Call { addr: 29, arity: 2 }); // 5
    code.push(Op::Emit);                        // 6
    // Wait: we want Halt right after Emit! Let's jump or place Halt at 7 and shift!
    let _ = prog;
    let mut c2: Vec<Op> = vec![
        Op::Push(12),                    // 0
        Op::Call { addr: 8, arity: 1 },  // 1
        Op::Emit,                        // 2
        Op::Push(1071),                  // 3
        Op::Push(462),                   // 4
        Op::Call { addr: 30, arity: 2 }, // 5
        Op::Emit,                        // 6
        Op::Halt,                        // 7
        // fib(n = local 0): local1=a=0, local2=b=1
        Op::Push(0),                     // 8
        Op::Store(1),                    // 9
        Op::Push(1),                     // 10
        Op::Store(2),                    // 11
        // loop @ 12:
        Op::Load(0),                     // 12
        Op::Jz(27),                      // 13
        Op::Load(1),                     // 14
        Op::Load(2),                     // 15
        Op::Add,                         // 16
        Op::Load(2),                     // 17
        Op::Store(1),                    // 18
        Op::Store(2),                    // 19
        Op::Load(0),                     // 20
        Op::Push(1),                     // 21
        Op::Sub,                         // 22
        Op::Store(0),                    // 23
        Op::Jmp(12),                     // 24
        Op::Push(0),                     // 25 (unused pad)
        Op::Pop,                         // 26
        // end @ 27:
        Op::Load(1),                     // 27
        Op::Ret,                         // 28
        Op::Halt,                        // 29 (pad)
        // gcd(a = local 0, b = local 1) @ 30:
        Op::Load(1),                     // 30
        Op::Jz(40),                      // 31
        Op::Load(0),                     // 32
        Op::Load(1),                     // 33
        Op::Mod,                         // 34
        Op::Load(1),                     // 35
        Op::Store(0),                    // 36
        Op::Store(1),                    // 37
        Op::Jmp(30),                     // 38
        Op::Halt,                        // 39 (pad)
        // end @ 40:
        Op::Load(0),                     // 40
        Op::Ret,                         // 41
    ];
    let _ = code.len();
    let mut vm: Vm = Vm::new(32);
    match vm.run(&c2, 10000) {
        Ok(out) => println!("vm_ok={:?}", out),
        Err(e) => println!("vm_err={}", e),
    }

    c2.clear();
    c2.push(Op::Push(42));
    c2.push(Op::Push(0));
    c2.push(Op::Div);
    c2.push(Op::Halt);
    let mut vm2: Vm = Vm::new(8);
    match vm2.run(&c2, 100) {
        Ok(out) => println!("vm2_ok={:?}", out),
        Err(e) => println!("vm2_err={}", e),
    }
}
