#[repr(C)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

#[no_mangle]
pub extern "C" fn point_dist_sq(p: Point2D) -> f64 {
    p.x * p.x + p.y * p.y
}

#[no_mangle]
pub extern "C" fn fast_add(a: i32, b: i32) -> i32 {
    a + b
}
