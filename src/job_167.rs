pub struct WeightBracket {
    pub max_grams: u32,
    pub cents_per_package: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ShippingError {
    InvalidBrackets,
    WeightNotCovered,
    TotalOverflow,
}

/// Total shipping in cents for identical packages, each priced by its own weight.
///
/// Supply at least one bracket in strictly increasing order of inclusive limits.
/// The first bracket includes zero. Give it a limit of zero to price that case
/// separately. Weights above the last limit have no quoted rate.
pub fn shipping_cost_cents(
    grams_per_package: u32,
    quantity: u32,
    brackets: &[WeightBracket],
) -> Result<u32, ShippingError> {
    if brackets.is_empty() || brackets.windows(2).any(|b| b[0].max_grams >= b[1].max_grams) {
        return Err(ShippingError::InvalidBrackets);
    }

    let bracket = brackets
        .iter()
        .find(|b| grams_per_package <= b.max_grams)
        .ok_or(ShippingError::WeightNotCovered)?;

    bracket
        .cents_per_package
        .checked_mul(quantity)
        .ok_or(ShippingError::TotalOverflow)
}
