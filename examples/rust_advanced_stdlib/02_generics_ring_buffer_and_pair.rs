struct Pair<A, B> {
    first: A,
    second: B,
}

fn swap_pair<A, B>(p: Pair<A, B>) -> Pair<B, A> {
    Pair {
        first: p.second,
        second: p.first,
    }
}

fn clamp_val<T: PartialOrd>(v: T, lo: T, hi: T) -> T {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

struct RingBuffer<T> {
    buf: Vec<T>,
    cap: usize,
    head: usize,
    len: usize,
}

impl<T> RingBuffer<T> {
    fn new(cap: usize) -> Self {
        Self {
            buf: Vec::new(),
            cap,
            head: 0,
            len: 0,
        }
    }

    fn push_item(&mut self, item: T) {
        if self.buf.len() < self.cap {
            self.buf.push(item);
            self.len = self.buf.len();
        } else {
            self.buf[self.head] = item;
            self.head = (self.head + 1) % self.cap;
        }
    }

    fn size(&self) -> usize {
        self.len
    }

    fn at_logical(&self, idx: usize) -> &T {
        let phys: usize = if self.buf.len() < self.cap {
            idx
        } else {
            (self.head + idx) % self.cap
        };
        &self.buf[phys]
    }
}

fn main() {
    let mut rb_i: RingBuffer<i32> = RingBuffer::<i32>::new(4);
    for i in 1..=7 {
        rb_i.push_item(i * 10);
    }
    print!("rb_i({}):", rb_i.size());
    for i in 0..rb_i.size() {
        print!(" {}", rb_i.at_logical(i));
    }
    println!();

    let mut rb_s: RingBuffer<String> = RingBuffer::<String>::new(3);
    rb_s.push_item(String::from("one"));
    rb_s.push_item(String::from("two"));
    rb_s.push_item(String::from("three"));
    rb_s.push_item(String::from("four"));
    print!("rb_s({}):", rb_s.size());
    for i in 0..rb_s.size() {
        print!(" {}", rb_s.at_logical(i));
    }
    println!();

    let p: Pair<i32, String> = Pair {
        first: clamp_val(150, 0, 100),
        second: String::from("ok"),
    };
    let sp: Pair<String, i32> = swap_pair(p);
    println!("swapped=({}, {}) f64_clamp={:.2}", sp.first, sp.second, clamp_val(-2.5, 0.0, 10.0));
}
