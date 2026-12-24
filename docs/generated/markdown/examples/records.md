# records.blasto

```blasto
interface Drink {
    name: string;
    price: u32;
}

/// Read the price of one drink.
/// test(price() === 3);
function price(): u32 {
    const tea: Drink = { name: "Tea", price: 3 };
    return tea.price;
}

function main(): void {
    console.log(price());
}
```
