/// Returns one integer average per full window, in order, truncating toward zero.
/// A window longer than the input gives an empty vector. A zero window or
/// arithmetic overflow returns `None`.
pub fn moving_average(values: &[i64], window: usize) -> Option<Vec<i64>> {
    if window == 0 {
        return None;
    }
    if window > values.len() {
        return Some(Vec::new());
    }

    // The sum can exceed i64 even when every value and the average fit.
    let mut sum = 0_i128;
    let divisor = window as i128;
    let mut averages = Vec::with_capacity(values.len() - window + 1);
    for (index, &value) in values.iter().enumerate() {
        if index >= window {
            sum = sum.checked_sub(i128::from(values[index - window]))?;
        }
        sum = sum.checked_add(i128::from(value))?;
        if index + 1 >= window {
            averages.push(i64::try_from(sum / divisor).ok()?);
        }
    }
    Some(averages)
}
