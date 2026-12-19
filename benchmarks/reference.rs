#![forbid(unsafe_code)]

// Same typed inputs, checked conversion and rounding rule as examples/discount.blasto.
fn due(cents: u32, pct: u8) -> u32 {
    let value = u64::from(cents) * (100 - u64::from(pct)) / 100;
    u32::try_from(value).expect("price fits u32")
}

fn main() {
    let half = due(101, 50);
    println!("{}", half);
    println!("{}", due(4000000000, 25));
}
