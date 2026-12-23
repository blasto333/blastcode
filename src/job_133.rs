#[derive(Debug, PartialEq, Eq)]
pub struct PasswordStrength {
    pub length: u64,
    pub digits: u64,
    pub symbols: u64,
    pub meets_minimum_length: bool,
}

/// Count Unicode scalar values, ASCII digits and ASCII punctuation in one pass.
/// Pass `text.chars()` or a character stream. Only the counts and the result
/// of the caller's length check are retained.
pub fn check_password(
    chars: impl IntoIterator<Item = char>,
    minimum_length: u64,
) -> PasswordStrength {
    let mut length = 0;
    let mut digits = 0;
    let mut symbols = 0;
    for ch in chars {
        length += 1;
        if ch.is_ascii_digit() {
            digits += 1;
        } else if ch.is_ascii_punctuation() {
            symbols += 1;
        }
    }
    PasswordStrength {
        length,
        digits,
        symbols,
        meets_minimum_length: length >= minimum_length,
    }
}
