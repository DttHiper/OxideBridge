fn rle_encode(input: &String) -> String {
    let bytes: Vec<u8> = input.as_bytes().to_vec();
    if bytes.is_empty() {
        return String::new();
    }
    let mut out: String = String::new();
    let mut i: usize = 0;
    while i < bytes.len() {
        let cur: u8 = bytes[i];
        let mut count: usize = 1;
        while i + count < bytes.len() && bytes[i + count] == cur {
            count += 1;
        }
        let ch: char = cur as char;
        out.push_str(&format!("{}{}", count, ch));
        i += count;
    }
    out
}

fn rle_decode(encoded: &String) -> String {
    let mut out: String = String::new();
    let mut count: usize = 0;
    for ch in encoded.chars() {
        if ch.is_ascii_digit() {
            count = count * 10 + ((ch as usize) - ('0' as usize));
        } else {
            let reps: usize = if count == 0 { 1 } else { count };
            for _ in 0..reps {
                out.push_str(&ch.to_string());
            }
            count = 0;
        }
    }
    out
}

fn tokenize_kv(line: &String) -> Vec<(String, String)> {
    let mut res: Vec<(String, String)> = Vec::new();
    let trimmed: String = line.trim().to_string();
    for part in trimmed.split(';') {
        let item: String = part.trim().to_string();
        if item.is_empty() || item.starts_with('#') {
            continue;
        }
        let kv: Vec<&str> = item.split('=').collect();
        if kv.len() == 2 {
            let k: String = kv[0].trim().to_lowercase();
            let v: String = kv[1].trim().to_uppercase();
            res.push((k, v));
        }
    }
    res
}

fn main() {
    let raw: String = String::from("AAAABBBCCDAAXXXXYYYYYYZ");
    let enc: String = rle_encode(&raw);
    let dec: String = rle_decode(&enc);
    println!("enc={} roundtrip={}", enc, dec == raw);

    let cfg: String = String::from("  Host = LocalHost ; Port = 8080 ; Mode = Release ; #ignored=1 ; ");
    let pairs: Vec<(String, String)> = tokenize_kv(&cfg);
    for (k, v) in &pairs {
        println!("kv: {} -> {} (ends_t={})", k, v, v.ends_with("HOST"));
    }
}
