#[derive(Debug, PartialEq, Eq)]
pub struct Change {
    pub quarters: u64,
    pub dimes: u64,
    pub nickels: u64,
    pub pennies: u64,
    pub total_coins: u64,
}

/// Make exact change for any `u64` cent amount using the fewest coins.
/// Assumes an unlimited supply of each denomination.
pub fn vending_change(cents: u64) -> Change {
    // Five pennies, two nickels, three dimes, or two dimes and a nickel
    // can each be exchanged for fewer coins. So an optimal payout has
    // at most 24 cents in smaller coins after taking quarters.
    let quarters = cents / 25;
    let after_quarters = cents % 25;
    let dimes = after_quarters / 10;
    let after_dimes = after_quarters % 10;
    let nickels = after_dimes / 5;
    let pennies = after_dimes % 5;

    Change {
        quarters,
        dimes,
        nickels,
        pennies,
        total_coins: quarters + dimes + nickels + pennies,
    }
}
