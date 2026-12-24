# lists.blasto

```blasto
/// Keep drinks that cost 5 or less.
/// test(affordable() === 2);
function affordable(): u32 {
    const prices: u32[] = [3, 8, 5];
    let count = 0;
    for (const price of prices) {
        if (price <= 5) {
            count = count + 1;
        }
    }
    return count;
}

function main(): void {
    console.log(affordable());
}
```
