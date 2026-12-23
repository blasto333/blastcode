/// Keeps the first entry of each run of equal values, reusing the input vector.
/// For example, `[1, 1, 2, 1]` becomes `[1, 2, 1]`.
#[must_use]
pub fn dedup_consecutive<T: PartialEq>(mut entries: Vec<T>) -> Vec<T> {
    entries.dedup();
    entries
}
