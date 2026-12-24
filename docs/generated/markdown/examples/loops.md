# loops.blasto

```blasto
/// Add the prices in a list.
/// test(total() === 9);
function total(): u32 {
    const prices = [4, 3, 2];
    let sum = 0;
    for (const price of prices) {
        sum = sum + price;
    }
    return sum;
}

function main(): void {
    console.log(total());
}
```
