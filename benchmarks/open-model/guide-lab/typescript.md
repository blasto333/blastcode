# Write one Blasto file

Write only Blasto. Use the requested parameter names, types and order. Blasto passes typed command-line arguments to `function main`. Give each function a result type. Use `void` for a function that prints without returning a value. End each statement with a semicolon. Each `console.log` writes one line.

Use the development compiler after 0.4.0.

## Print a shelf label

The art books belong on shelf 4. Print the number and topic on one line.

Arguments `[4, "Art"]`

In TypeScript, the first input is a number.

```typescript
function main(shelf: number, topic: string): void {
    console.log(`Shelf ${shelf} - ${topic}`);
}
```

For a whole shelf number in Blasto, use `u32` (an unsigned 32-bit integer). Keep the template string with both spaces around the dash.

```blasto
function main(shelf: u32, topic: string): void {
    console.log(`Shelf ${shelf} - ${topic}`);
}
```

```output
Shelf 4 - Art
```

## Check whether a book is available

With zero copies on the shelf, the book is on loan.

Arguments `[0]`

TypeScript uses a condition to choose one of two strings.

```typescript
function main(copies: number): void {
    const status = copies > 0 ? "Available" : "On loan";
    console.log(status);
}
```

Keep `const` and the conditional expression. Use `u32` for the book count.

```blasto
function main(copies: u32): void {
    const status = copies > 0 ? "Available" : "On loan";
    console.log(status);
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

function main(weeks: number): void {
    console.log(days(weeks));
}
```

Keep `return` and the multiplication. Use `u32` for both counts. Put the comparison in `test` so it runs during testing.

```blasto
function days(weeks: u32): u32 {
    return weeks * 7;
}

test(days(2) === 14);

function main(weeks: u32): void {
    console.log(days(weeks));
}
```

```output
21
```

## Add up books returned over three days

Two books came back on Monday, five on Tuesday and one on Wednesday. That makes eight.

Arguments `[]`

TypeScript loops over an array of numbers.

```typescript
function main(): void {
    const counts: number[] = [2, 5, 1];
    let total = 0;
    for (const count of counts) {
        total += count;
    }
    console.log(total);
}
```

Use `u32[]` in Blasto. Keep `let` for the changing total and `for...of` for the loop. The total goes from 0 to 2, then 7, then 8.

```blasto
function main(): void {
    const counts: u32[] = [2, 5, 1];
    let total = 0;
    for (const count of counts) {
        total += count;
    }
    console.log(total);
}
```

```output
8
```
