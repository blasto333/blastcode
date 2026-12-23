/// Checks a nonempty string of ASCII digits, including its final Luhn check digit.
pub fn luhn_check(digits: &str) -> bool {
    if digits.is_empty() {
        return false;
    }

    let mut remainder = 0;
    for (position, byte) in digits.bytes().rev().enumerate() {
        if !byte.is_ascii_digit() {
            return false;
        }

        // The rightmost digit stays unchanged. Double every second digit to its left.
        let mut digit = byte - b'0';
        if position % 2 == 1 {
            digit *= 2;
            if digit > 9 {
                digit -= 9;
            }
        }
        remainder = (remainder + digit) % 10;
    }
    remainder == 0
}
