//! Whole-degree conversions truncate the final temperature toward zero.
//! Wide intermediates keep representable results even at the signed limits.

/// Convert Celsius to Fahrenheit, returning `None` if the result exceeds `i64`.
pub fn celsius_to_fahrenheit(celsius: i64) -> Option<i64> {
    // Include the offset before division so -1 °C becomes 30 °F.
    let fifths = i128::from(celsius).checked_mul(9)?.checked_add(32 * 5)?;
    i64::try_from(fifths / 5).ok()
}

/// Convert Fahrenheit to Celsius. Both `i64` endpoints have a valid result.
pub fn fahrenheit_to_celsius(fahrenheit: i64) -> Option<i64> {
    let ninths = i128::from(fahrenheit).checked_sub(32)?.checked_mul(5)?;
    i64::try_from(ninths / 9).ok()
}
