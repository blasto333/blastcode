/// Charge the base fare plus the per-mile rate for each started mile.
/// Distance is in hundredths of a mile, so 0 costs just the base fare
/// and 125 (1.25 miles) costs the base fare plus two miles.
/// Returns `None` if the mileage charge or total overflows `u64` cents.
pub fn taxi_fare_cents(
    base_cents: u64,
    cents_per_mile: u64,
    hundredths_of_mile: u64,
) -> Option<u64> {
    let billable_miles = hundredths_of_mile.div_ceil(100);
    let mileage_cents = cents_per_mile.checked_mul(billable_miles)?;
    base_cents.checked_add(mileage_cents)
}
