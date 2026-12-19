# Write one Blasto file

Write only Blasto. Use the requested parameter names, types and order. Blasto calls `fn main` with the command-line arguments already converted. Only `main` prints. Each `print` ends a line. Put a semicolon between consecutive `print` calls.

These examples use the development version after 0.4.0.

## Print a shelf label

The art books belong on shelf 4. Print the number and topic on one line.

Arguments `[4, "Art"]`

Give each input a name followed by its type. Here `shelf` takes the first argument as a whole number (`u32`, an unsigned 32-bit integer). The second argument goes to `topic` as text (`str`). You can print both values as they are.

Read the pieces of the label from left to right. Put a comma between pieces. A comma adds no space, so keep the space after “Shelf” and both spaces around the dash inside the quotes.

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

Use `if` to choose a value. Check whether `copies` is greater than zero. When it is, take the first value. Otherwise take the value after `else`. Both choices give text.

Use `let` to name that value. End the whole assignment with a semicolon. Print the chosen word or phrase once.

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

Give the calculation its own function. The type after `->` tells you what comes back. The optional `!pure` here marks a helper that only calculates a value. Finish with the answer itself, without a final semicolon.

The separate `test` checks that two weeks make 14 days. It runs during testing. When the program runs, `main` passes three weeks to `days` and prints the result.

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

Put the daily counts in a list. Use `let` for the list, which stays the same. Start the total at zero with `let mut` so it can change.

Use `for count in counts` to visit each number once. Add it to the previous total and save the new value with `=`. The total goes from 0 to 2, then 7, then 8. Print once after the loop.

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
