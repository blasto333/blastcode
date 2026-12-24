# enums.blasto

```blasto
enum Status {
    Open,
    Closed,
}

/// Name the cafe status.
/// test(label() === "Open");
function label(): string {
    return match (Status.Open) {
        Status.Open => "Open",
        Status.Closed => "Closed",
    };
}

function main(): void {
    console.log(label());
}
```
