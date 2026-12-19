# Write one Blasto file

Write only Blasto. Use the requested parameter names, types and order. Blasto calls `fn main` with the command-line arguments already converted. Only `main` prints. Each `print` ends a line. Put a semicolon between consecutive `print` calls.

These examples use the development version after 0.4.0.

## Print a shelf label

The art books belong on shelf 4. Print the number and topic on one line.

Arguments `[4, "Art"]`

For each TypeScript example, imagine calling `main` with the arguments shown. Map `function` to `fn` and `string` to `str`. For this shelf `number`, use `u32` (an unsigned 32-bit integer).

```typescript
function main(shelf: number, topic: string) {
    console.log(`Shelf ${shelf} - ${topic}`);
}
```

Replace `console.log` with `print` and split the template literal into comma-separated pieces. Keep the spaces inside the quotes. Commas add no spaces.

```blasto
fn main(shelf: u32, topic: str) {
    print("Shelf ", shelf, " - ", topic)
}
```

```output
Shelf 4 - Art
```

## Check whether a book is available

With zero copies on the shelf, the book is on loan.

Arguments `[0]`

The TypeScript conditional picks one of two strings.

```typescript
function main(copies: number) {
    const status = copies > 0 ? "Available" : "On loan";
    console.log(status);
}
```

Use `let` for this `const`. Replace `? :` with `if` and `else`, put each value in braces and end the assignment with a semicolon.

```blasto
fn main(copies: u32) {
    let status = if copies > 0 { "Available" } else { "On loan" };
    print(status)
}
```

```output
On loan
```

## Convert loan weeks to days

A three-week loan lasts 21 days.

Arguments `[3]`

The TypeScript helper returns a number. The assertion checks a separate two-week loan.

```typescript
function days(weeks: number): number {
    return weeks * 7;
}

console.assert(days(2) === 14);

function main(weeks: number) {
    console.log(days(weeks));
}
```

Use `-> u32 !pure` for this calculation. Drop `return` and the final semicolon. Blasto runs `test` separately during testing.

```blasto
fn days(weeks: u32) -> u32 !pure {
    weeks * 7
}

test days(2) == 14

fn main(weeks: u32) {
    print(days(weeks))
}
```

```output
21
```

## Add up books returned over three days

Two books came back on Monday, five on Tuesday and one on Wednesday. That makes eight.

Arguments `[]`

The TypeScript loop visits each daily count with `for...of`. The total goes from 0 to 2, then 7, then 8.

```typescript
function main() {
    const counts = [2, 5, 1];
    let total = 0;
    for (const count of counts) {
        total = total + count;
    }
    console.log(total);
}
```

Use `let` for the fixed list and `let mut` for the changing total. Loop with `for count in counts`. Keep the assignment and print once after the loop.

```blasto
fn main() {
    let counts = [2, 5, 1];
    let mut total = 0;
    for count in counts {
        total = total + count;
    }
    print(total)
}
```

```output
8
```
