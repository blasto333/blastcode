# Write one Blasto file

Write only Blasto. Use the requested parameter names, types and order. Blasto passes typed command-line arguments to `function main`. Give each function a result type. Use `void` for a function that prints without returning a value. End each statement with a semicolon. Each `console.log` writes one line.

Use the development compiler after 0.4.0.

## Print a shelf label

The art books belong on shelf 4. Print the number and topic on one line.

Arguments `[4, "Art"]`

The first input is a whole number (`u32`). The second is text (`string`). Put the label between backticks. Each `${...}` inserts a value. Keep the spaces around the dash inside the label.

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

Use `const` to name a value that stays the same. The condition before `?` chooses the first answer when true and the second when false. Both answers are strings.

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

The helper takes weeks and returns days. Both are unsigned 32-bit integers. Use `return` for the calculation. The separate `test` runs during testing. When the program runs, `main` prints the result for three weeks.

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

Store the counts in an array. Start the total at zero with `let` so it can change. Visit each count once with `for...of`. Add each count to the total with `+=`. The total goes from 0 to 2, then 7, then 8. Print once after the loop.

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
