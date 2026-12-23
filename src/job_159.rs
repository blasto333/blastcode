/// Rotates `items` left in place, wrapping counts at the list length.
/// An empty list stays empty for any count.
pub fn rotate_left<T>(items: &mut [T], count: usize) {
    if !items.is_empty() {
        items.rotate_left(count % items.len());
    }
}
