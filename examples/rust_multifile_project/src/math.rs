pub const BASE_BONUS: i32 = 5;

fn internal_scale(v: i32) -> i32 {
    v * 2 + 1
}

pub fn clamp_score(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        return lo;
    }
    if v > hi {
        return hi;
    }
    v
}

pub fn compute_boost(power: i32) -> i32 {
    internal_scale(power) + BASE_BONUS
}
