/// Returns the greatest common divisor of two signed integers, or zero for (0, 0).
/// The unsigned result can represent the magnitude of `i64::MIN`.
pub fn gcd(a: i64, b: i64) -> u64 {
    let mut a = a.unsigned_abs();
    let mut b = b.unsigned_abs();

    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
