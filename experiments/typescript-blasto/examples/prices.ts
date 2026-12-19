function countAffordable(prices: u32[], limit: u32): u32 {
    let count: u32 = 0;
    for (const price of prices) {
        if (price <= limit) {
            count += 1;
        }
    }
    return count;
}

function main(limit: u32): void {
    const prices = [4, 5, 6];
    console.log(countAffordable(prices, limit));
}
