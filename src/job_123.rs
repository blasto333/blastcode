use std::fmt::Write as _;

// Match the per-result UTF-8 limit in builtins.rs.template.
const MAX_TEXT_BYTES: usize = 1024 * 1024;

/// Encode each run of identical Unicode scalars as the letter and its decimal
/// count, including singletons. For example, "aaééa" becomes "a2é2a1".
/// Return an error if the encoded text would exceed 1 MiB.
pub fn run_length_encode(input: &str) -> Result<String, &'static str> {
    let mut letters = input.chars().peekable();
    let mut encoded = String::new();

    while let Some(letter) = letters.next() {
        let mut count = 1usize;
        while letters.next_if_eq(&letter).is_some() {
            count += 1;
        }

        let digits = count.ilog10() as usize + 1;
        if encoded.len() + letter.len_utf8() + digits > MAX_TEXT_BYTES {
            return Err("text result exceeds 1 MiB");
        }
        write!(encoded, "{letter}{count}").expect("writing to a String cannot fail");
    }

    Ok(encoded)
}
