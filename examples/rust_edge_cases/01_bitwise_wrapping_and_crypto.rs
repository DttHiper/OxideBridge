fn crc32_ieee(data: &Vec<u8>) -> u32 {
    let mut crc: u32 = 0xffffffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1u32) != 0 {
                crc = (crc >> 1) ^ 0xedb88320u32;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn fnv1a_64(data: &Vec<u8>) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325u64;
    let prime: u64 = 0x00000100000001b3u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(prime);
    }
    h
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15u64);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9u64);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111ebu64);
    x ^ (x >> 31)
}

fn mix_u32(mut v: u32) -> u32 {
    v |= 0x0f0f0001u32;
    v &= 0xfffffff7u32;
    v = v.rotate_left(7).wrapping_add(v.rotate_right(5));
    v <<= 2;
    v >>= 1;
    v.wrapping_sub(0x12345678u32)
}

fn main() {
    let msg: Vec<u8> = vec![b_val(79), b_val(120), b_val(105), b_val(100), b_val(101), b_val(33)];
    let crc: u32 = crc32_ieee(&msg);
    let fnv: u64 = fnv1a_64(&msg);
    let sm1: u64 = splitmix64(fnv);
    let sm2: u64 = splitmix64(sm1);
    let mixed: u32 = mix_u32(crc);

    println!("crc={:08x} fnv={:016x}", crc, fnv);
    println!("sm1={:016x} sm2={:016x}", sm1, sm2);
    println!(
        "mixed={:08x} ones={} lz={} tz={}",
        mixed,
        mixed.count_ones(),
        mixed.leading_zeros(),
        mixed.trailing_zeros()
    );
    let neg_mask: u32 = !0x00ff00ffu32;
    println!("not={:08x} ones={}", neg_mask, neg_mask.count_ones());
}

fn b_val(x: u8) -> u8 {
    x
}
