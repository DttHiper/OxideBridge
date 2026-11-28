use std::collections::BTreeMap;

type ScoreTable = BTreeMap<String, i32>;
type FixedBuf = [i32; 8];

const APP_TAG: &str = "OXIDE_KW_TEST";
const SCALE: i32 = 4;

struct Record {
    class: i32,
    template: String,
    register: bool,
    export: i32,
}

impl Record {
    fn new(class: i32, template: String, register: bool, export: i32) -> Self {
        Self {
            class,
            template,
            register,
            export,
        }
    }

    fn operator(&self, namespace: i32) -> i32 {
        let mut try_val: i32 = self.class * SCALE + self.export + namespace;
        if self.register {
            try_val += 100;
        }
        try_val
    }
}

fn delete(catch: i32, default: i32) -> i32 {
    if catch > default {
        catch - default
    } else {
        default - catch
    }
}

fn main() {
    let rec: Record = Record::new(7, String::from("alpha"), true, 12);
    let mut table: ScoreTable = BTreeMap::new();
    table.insert(rec.template.clone(), rec.operator(5));
    table.insert(String::from("beta"), delete(19, 4));

    let mut arr: FixedBuf = [0; 8];
    for i in 0..8usize {
        arr[i] = (i as i32) * 3 + 1;
    }

    println!("tag={} arr[5]={}", APP_TAG, arr[5]);
    for (k, v) in &table {
        println!("{} => {}", k, v);
    }
}
