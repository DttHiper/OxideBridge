use std::collections::{BTreeMap, HashMap};

struct TrieNode {
    children: BTreeMap<char, usize>,
    is_end: bool,
}

struct Trie {
    nodes: Vec<TrieNode>,
}

impl Trie {
    fn new() -> Self {
        Self {
            nodes: vec![TrieNode {
                children: BTreeMap::new(),
                is_end: false,
            }],
        }
    }

    fn insert(&mut self, word: &String) {
        let mut cur: usize = 0;
        for ch in word.chars() {
            let next_idx: usize = match self.nodes[cur].children.get(&ch) {
                Some(id) => *id,
                None => {
                    let id: usize = self.nodes.len();
                    self.nodes.push(TrieNode {
                        children: BTreeMap::new(),
                        is_end: false,
                    });
                    self.nodes[cur].children.insert(ch, id);
                    id
                }
            };
            cur = next_idx;
        }
        self.nodes[cur].is_end = true;
    }

    fn collect_dfs(&self, node_idx: usize, prefix: String, out: &mut Vec<String>) {
        if self.nodes[node_idx].is_end {
            out.push(prefix.clone());
        }
        for (ch, child_idx) in &self.nodes[node_idx].children {
            let mut next_p: String = prefix.clone();
            next_p.push_str(&ch.to_string());
            self.collect_dfs(*child_idx, next_p, out);
        }
    }

    fn autocomplete(&self, prefix: &String) -> Vec<String> {
        let mut cur: usize = 0;
        for ch in prefix.chars() {
            match self.nodes[cur].children.get(&ch) {
                Some(id) => { cur = *id; }
                None => return Vec::new(),
            }
        }
        let mut out: Vec<String> = Vec::new();
        self.collect_dfs(cur, prefix.clone(), &mut out);
        out
    }
}

struct CacheEntry<V> {
    key: String,
    val: V,
    last_used: u64,
}

struct LruCache<V> {
    cap: usize,
    clock: u64,
    entries: Vec<CacheEntry<V>>,
    index: HashMap<String, usize>,
    hits: usize,
    misses: usize,
}

impl<V> LruCache<V> {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            clock: 0,
            entries: Vec::new(),
            index: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    fn get_val(&mut self, key: &String) -> Option<&V> {
        self.clock += 1;
        if let Some(idx) = self.index.get(key) {
            let i: usize = *idx;
            self.hits += 1;
            self.entries[i].last_used = self.clock;
            return Some(&self.entries[i].val);
        }
        self.misses += 1;
        None
    }

    fn put(&mut self, key: String, val: V) {
        self.clock += 1;
        if let Some(idx) = self.index.get(&key) {
            let i: usize = *idx;
            self.entries[i].val = val;
            self.entries[i].last_used = self.clock;
            return;
        }
        if self.entries.len() < self.cap {
            let idx: usize = self.entries.len();
            self.index.insert(key.clone(), idx);
            self.entries.push(CacheEntry {
                key,
                val,
                last_used: self.clock,
            });
        } else {
            let mut lru_idx: usize = 0;
            for i in 1..self.entries.len() {
                if self.entries[i].last_used < self.entries[lru_idx].last_used {
                    lru_idx = i;
                }
            }
            let old_key: String = self.entries[lru_idx].key.clone();
            self.index.remove(&old_key);
            self.index.insert(key.clone(), lru_idx);
            self.entries[lru_idx] = CacheEntry {
                key,
                val,
                last_used: self.clock,
            };
        }
    }
}

fn main() {
    let mut trie: Trie = Trie::new();
    let words: Vec<String> = vec![
        String::from("rust"),
        String::from("rustacean"),
        String::from("run"),
        String::from("runner"),
        String::from("oxide"),
        String::from("oxidize"),
    ];
    for w in &words {
        trie.insert(w);
    }
    let ac_ru: Vec<String> = trie.autocomplete(&String::from("ru"));
    let ac_ox: Vec<String> = trie.autocomplete(&String::from("ox"));
    println!("ac_ru={:?}", ac_ru);
    println!("ac_ox={:?}", ac_ox);

    let mut cache: LruCache<i32> = LruCache::<i32>::new(3);
    cache.put(String::from("a"), 10);
    cache.put(String::from("b"), 20);
    cache.put(String::from("c"), 30);
    let _ = cache.get_val(&String::from("a"));
    cache.put(String::from("d"), 40); // evicts "b"
    let va: i32 = *cache.get_val(&String::from("a")).unwrap_or(&-1);
    let vb: i32 = *cache.get_val(&String::from("b")).unwrap_or(&-1);
    let vc: i32 = *cache.get_val(&String::from("c")).unwrap_or(&-1);
    let vd: i32 = *cache.get_val(&String::from("d")).unwrap_or(&-1);
    println!(
        "a={} b={} c={} d={} hits={} misses={}",
        va, vb, vc, vd, cache.hits, cache.misses
    );
}
