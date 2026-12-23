/// Count nonempty words separated by spaces, tabs or line feeds.
/// Reject input larger than Blasto's 1 MiB UTF-8 text limit.
pub fn count_words(text: &str) -> Result<usize, &'static str> {
    const MAX_TEXT_BYTES: usize = 1024 * 1024;
    if text.len() > MAX_TEXT_BYTES {
        return Err("text exceeds 1 MiB");
    }

    // ASCII separators cannot occur inside a multibyte UTF-8 character.
    Ok(text
        .as_bytes()
        .split(|byte| matches!(byte, b' ' | b'\t' | b'\n'))
        .filter(|word| !word.is_empty())
        .count())
}
