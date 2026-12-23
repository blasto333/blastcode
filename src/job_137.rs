/// Wraps at spaces, measuring width in Unicode scalar values like Blasto's string.length.
/// Each line keeps whole words separated by one space. A word wider than the
/// limit gets its own line. Existing line breaks are preserved. Zero width is invalid.
pub fn word_wrap(text: &str, width: usize) -> Result<String, &'static str> {
    if width == 0 {
        return Err("word wrap needs a positive width");
    }

    let mut wrapped = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let content = line.trim_end_matches(['\r', '\n']);
        let mut used = 0;
        for word in content.split(' ').filter(|word| !word.is_empty()) {
            let len = word.chars().count();
            if used > 0 {
                if used + 1 + len <= width {
                    wrapped.push(' ');
                    used += 1;
                } else {
                    wrapped.push('\n');
                    used = 0;
                }
            }
            wrapped.push_str(word);
            used += len;
        }
        wrapped.push_str(&line[content.len()..]);
    }
    Ok(wrapped)
}
