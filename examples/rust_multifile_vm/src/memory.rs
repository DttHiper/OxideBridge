use std::collections::HashMap;

fn helper(x: i32) -> i32 {
    x * 10
}

pub struct MemoryBank {
    pub slots: HashMap<String, i32>,
    pub reads: i32,
}

impl MemoryBank {
    pub fn new() -> Self {
        MemoryBank {
            slots: HashMap::new(),
            reads: 0,
        }
    }

    pub fn write_slot(&mut self, key: String, val: i32) {
        self.slots.insert(key, val);
    }

    pub fn read_slot(&mut self, key: &str) -> Result<i32, String> {
        self.reads += 1;
        match self.slots.get(key) {
            Some(v) => Ok(*v),
            None => Err(format!("missing_slot:{}", key)),
        }
    }

    pub fn checksum(&self) -> i32 {
        helper(self.reads)
    }
}
