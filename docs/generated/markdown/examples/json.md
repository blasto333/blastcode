# json.blasto

```blasto
interface Drink {
    name: string;
}

/// Read a drink name from JSON.
/// test(drinkName() === "Tea");
function drinkName(): string {
    const drink: Drink = JSON.parse("{\"name\":\"Tea\"}");
    return drink.name;
}

function main(): void {
    console.log(drinkName());
}
```
