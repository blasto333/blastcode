# Runnable examples

## enums.blasto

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

## files.blasto

```blasto
import { readText, writeText } from "blasto:fs";

/// Save a menu, then read it back.
function main(): void {
    writeText("menu.txt", "Mint tea");
    console.log(readText("menu.txt"));
}
```

## hash.blasto

```blasto
import { sha256 } from "blasto:crypto";

/// Fingerprint a short note. The same text always gives the same hex.
function main(): void {
    console.log(sha256("Tea"));
}
```

## html.blasto

```blasto
/// Show a drink name in HTML. The template escapes the text.
/// test(page("Tea & cake") === "<p>Tea &amp; cake</p>");
function page(name: string): string {
    return html.template("<p>{{ name }}</p>");
}

function main(): void {
    console.log(page("Tea & cake"));
}
```

## http.blasto

```blasto
import { get } from "blasto:http";

/// Fetch a menu. Keep a backup if the kitchen is closed.
function main(): void {
    const menu = get("http://127.0.0.1:9/menu.txt") ?? "Ask at the counter";
    console.log(menu);
}
```

## json.blasto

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

## lists.blasto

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

## loops.blasto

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

## missing.blasto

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

## path.blasto

```blasto
import { extension, join } from "blasto:path";

/// Build a menu path and read its extension.
function main(): void {
    const menu = join("cafe", "menu.txt");
    console.log(menu);
    console.log(extension(menu));
}
```

## records.blasto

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

## seats.blasto

```blasto
/// Count seats for guests and staff.
/// test(seats(3, 1) === 4);
function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}

test(seats(0, 2) === 2);

function main(): void {
    console.log(seats(3, 1));
}
```

## sql.blasto

```blasto
import { query } from "blasto:sql";

/// Read drinks from SQLite. The address stays in DATABASE_URL.
function main(): void {
    console.log(query("SELECT name FROM drinks", "[]"));
}
```

## url.blasto

```blasto
import { decode, encode } from "blasto:url";

/// Encode a drink name for a web address, then decode it.
function main(): void {
    const encoded = encode("tea & cake");
    console.log(encoded);
    console.log(decode(encoded));
}
```
