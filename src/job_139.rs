/// Uppercase the first Unicode letter of each whitespace-separated word.
/// Preserve all spacing, punctuation and the case of the remaining letters.
///
/// Panics if the result exceeds Blasto's 1 MiB text limit.
pub fn title_case(text: &str) -> String {
    const MAX_TEXT: usize = 1024 * 1024;
    let mut result = String::with_capacity(text.len().min(MAX_TEXT));
    let mut needs_initial = true;

    for ch in text.chars() {
        if needs_initial && ch.is_alphabetic() {
            result.extend(ch.to_uppercase());
            needs_initial = false;
        } else {
            result.push(ch);
            if ch.is_whitespace() {
                needs_initial = true;
            }
        }
        assert!(result.len() <= MAX_TEXT, "text result exceeds 1 MiB");
    }
    result
}
