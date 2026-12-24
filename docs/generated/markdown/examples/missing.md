# missing.blasto

```blasto
/// Use a backup when a list has no first item.
/// test(firstOr("Tea") === "Tea");
function firstOr(fallback: string): string {
    const drinks: string[] = [];
    return drinks.at(0) ?? fallback;
}

function main(): void {
    console.log(firstOr("Tea"));
}
```
