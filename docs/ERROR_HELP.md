# Fix a compiler error

Run `blasto check main.blasto` to check your file without running the program. Start with the first error, make one change and check again.

Blasto 0.5.0 adds a short hint and a link when it recognizes a specific mistake. It chooses the hint locally. It never opens the link, calls a model or edits your source.

[Preview a compiler suggestion](https://blasto.dev/docs/#preview-a-compiler-suggestion) with `blasto check main.blasto --json --suggest`. You choose whether to use it.

## File extension

Save the program as plain text with the lowercase extension `.blasto`. If your editor adds `.txt`, rename `main.blasto.txt` to `main.blasto`. Run `blasto check main.blasto` from the same folder.

## Missing import

**Source preview after 0.5.0.** If you import only `apples` and later call `plums()`, Blasto points to that call. Check that `shop.blasto` exports both functions. If it does, use `import { apples, plums } from "./shop.blasto";` at the top of the calling file. When the import names a private or missing helper, Blasto points to its name in the list.

Use the [market example](../examples/market/) to see how to import an interface too. A helper used by another file stays out of scope until you import it directly. Keep private code private. The compiler gives a hint and leaves your files unchanged, even with `--suggest`.

## Package import

**Source preview after 0.7.0.** Use `import { price } from "pkg:acme/prices@v1";` to load a reusable `.blasto` library. Check the owner, repo and version. `blasto:http` still means the compiler module. See [Import a package](language/packages.md).

## Import conflict

Import each name once per file. If two modules both provide `get`, move one call to a separate file and export a helper with a distinct name, such as `readCart`. If your own helper shares a name with an import, rename the helper and its calls.

## Host operations

Some modules need a native program or server. If a Worker or WASI build points to a call such as `readText("menu.txt")`, read the file on the host and pass the text into your calculation.

**Source preview after 0.5.0.** A Blasto program can calculate the price of a meal. The app that runs it handles outside services. Calls such as `fetch(url)`, `db.query(text)` and `shell.exec(text)` have no built-in meaning. A local function with one of these names is still just a calculation.

To read text from a trusted web service, add `import { get } from "blasto:http";` and call `get(url)`. See [HTTP requests](language/http.md).

To read a database, add `import { query } from "blasto:sql";` and call `query(sql, params)`. See [SQL databases](language/sql.md), [PostgreSQL](language/postgres.md), [MySQL](language/mysql.md) and [MongoDB](language/mongodb.md).

To save text and use it again, add `import { get, set } from "blasto:redis";`. See [Redis](language/redis.md) and [Memcached](language/memcached.md).

To use files, messages or secrets in the cloud, add an import such as `import { s3Get } from "blasto:aws";`. See [AWS](language/aws.md), [Google Cloud](language/gcp.md), [Azure](language/azure.md), [DigitalOcean](language/digitalocean.md) and [Cloudflare](language/cloudflare.md).

To keep text files online, add `import { getFile } from "blasto:bunny";`, `import { download } from "blasto:dropbox";` or `import { download } from "blasto:gdrive";`. See [Bunny Storage](language/bunny.md), [Dropbox](language/dropbox.md) and [Google Drive](language/gdrive.md).

To read an inbox or send a reply, add `import { listMessages, send } from "blasto:gmail";`. The same jobs work with [Outlook](language/outlook.md), [Fastmail](language/fastmail.md), [IMAP](language/imap.md) and [SMTP](language/smtp.md).

To call a service such as OpenWeather, Zendesk or Spotify, add an import such as `import { current } from "blasto:openweather";`. Keep the key in an environment variable. See [web service modules](language/sdks.md).
To open a file on your own computer, add `import { readText } from "blasto:fs";`. For settings, dates, JSON, patterns and web addresses, see the [core modules](language/core-modules.md). They also read [CSV, YAML and TOML files](language/core-modules.md#spreadsheets). To run another program, add `import { run } from "blasto:process";`. See [other programs](language/core-modules.md#other-programs).

To call Stripe, Slack or another listed service, add an import such as `import { getCustomer } from "blasto:stripe";`. See [payments, messages and other services](language/services.md).

To open a file on your own computer, add `import { readText } from "blasto:fs";`. For settings, dates, JSON, patterns and web addresses, see the [core modules](language/core-modules.md). To run another program, add `import { run } from "blasto:process";`. See [other programs](language/core-modules.md#other-programs).

To encrypt text, protect a password or make a random value, add `import { encrypt } from "blasto:crypto";`. Keep the key in an environment variable. See [hashes, encryption and random values](language/crypto.md).

Keep the service address fixed in the host. Check who may read a record, then send data separately from the database query. Keep user text out of shell commands. Pass only the values the calculation needs. A [public GET route](https://blasto.dev/docs/web.md) cannot check who called it.

## Missing main

A helper can pass its tests and still leave you without a program to run. Add one `function main`. Call the helper there and print the answer.

```blasto
function next(stop: u32): u32 {
    return stop + 1;
}

test(next(4) === 5);

function main(): void {
    console.log(next(4));
}
```

```output
5
```

## Finish a helper

A helper with a result type needs to return an answer. Write `return total;` with a semicolon. Here a box holds six cups. Two boxes hold twelve.

```blasto
function cups(boxes: u32): u32 {
    const total = boxes * 6;
    return total;
}

function main(): void {
    console.log(cups(2));
}
```

```output
12
```

Check your answer with a test. For example, adding six to two would also compile.

## Missing result type

Write the type of the answer after the closing parenthesis. For example, `function price(): u32 { return 5; }` returns the number 5. Use `function main(): void {}` for an entry point that returns no value.

## Argument count

Match each value in a call to a parameter in the declaration. For example, `Math.max(3, 5)` needs two numbers and returns 5. Check the order and types too.

## Template tags

Close the innermost tag or block first. In `{% if ready %}<p>{{ name }}</p>{% endif %}`, the paragraph ends before the condition does. Close a loop with `{% endfor %}`.

## Missing brace

Use braces around each function body, loop and conditional block. Count the open blocks at the reported line. If a loop ends just before the function does, each needs its own `}`.

## Missing semicolon

Writing a card? To put the message below a name, use two `console.log` calls. End the first one with a semicolon.

```blasto
function main(): void {
    console.log("Sam");
    console.log("Happy birthday!");
}
```

```output
Sam
Happy birthday!
```

Look just before the reported position. End declarations, calls, assignments, returns, `break` and `continue` with `;`. Blasto checks a proposed copy before showing an edit. You can [save the suggestion in a new file](https://blasto.dev/docs/#save-a-suggested-fix).

```blasto
function main(): void {
    const seats = 4;
    console.log(seats);
}
```

```output
4
```

## Changing a value

If a number can change, declare it with `let`. Add one with `count = count + 1;`. For a parameter or loop item, change a local copy instead. Here three people arrive and one more joins them.

```blasto
function main(): void {
    let count = 3;
    count = count + 1;
    console.log(count);
}
```

```output
4
```

## Missing item

**Source preview after 0.5.0.** An empty price list is different from a free item. If Blasto points to `?.` in `prices[0]?.cents`, check the first position with `if (const price = prices[0])`. Read `price.cents` inside that block, even when it is zero. In `else`, decide what to show for an empty list.

To read the last item, use `names.at(-1) ?? "Empty"`. That also works when the list is empty. In `names[names.length - 1] ?? "Empty"`, subtracting one from zero fails before Blasto can check the position.

Give `.at()` one signed `i64` position and choose what to do if the item is missing. For a record, use `if (const price = prices.at(-1))` with an `else` branch. Read `price.cents` inside the first block. Blasto rejects a bare `.at()` read and optional chaining with `?.`.

A plain `prices[0].cents` stops the calculation if the list is empty. When reading a saved list, [check the list first](https://blasto.dev/docs/#handle-a-damaged-list). A row without a required field fails that check before you look for the first item.

## Missing match

**Source preview after 0.5.0.** A search can come up empty. If no name starts with J, this program prints `Guest`.

```blasto
function main(): void {
    const names = ["Sam", "Lee"];
    const guest = names.find(name => name.startsWith("J")) ?? "Guest";
    console.log(guest);
}
```

```output
Guest
```

When you need to take a different action, use [an if binding with an else branch](https://blasto.dev/docs/#find-a-snack-within-budget). Blasto asks you to choose how to handle a missing result.

With a source build, `.findLast()` checks the newest entry first when you keep a list in time order. The list might be empty or have no match. Use `if (const price = ...)` with an `else` branch to handle that case separately. A price of zero is a match.

If Blasto points to `?.` in `prices.findLast(row => row.item === item)?.cents`, put the search inside `if (const price = prices.findLast(row => row.item === item))`. Read `price.cents` inside that block. In `else`, decide what to show when the item has no price. The same pattern works with `find`.

If you already know which value to use when nothing matches, put it after `??`. The compiler leaves this choice to you. [Try a price lookup](https://blasto.dev/docs/#find-the-latest-price).

## Missing value

**Source preview after 0.6.0.** A map might not have the key you ask for. Write `totals.get(name) ?? 0` to choose a fallback. To take a different action, use `if (const total = totals.get(name))` with an `else` branch. A stored zero counts as a value. [Try counting votes](language/types.md#count-by-name-with-a-map).

## Slice positions

**Source preview after 0.5.0.** To show Tea from the end of a shopping list, check that the list has an item first. Then count from zero. In this list, Tea is at position 2.

```blasto
function main(): void {
    const names = ["Milk", "Bread", "Tea"];
    if (names.length > 0) {
        console.log(names.slice(names.length - 1, names.length).join(", "));
    }
}
```

```output
Tea
```

Give `.slice(start, end)` both positions. The copy stops before `end`. List slices use `u32`, so `names.slice(-1, names.length)` fails. For the first two items, use `names.slice(0, 2)`. Blasto leaves that choice to you, even with `--suggest`.

Text uses `i64` positions. A negative position counts back from the end. For example, `"Café".slice(-2, -1)` returns `"f"`.

## Text functions

Count the letters in `"Café"` and you get four. Storing that word takes five bytes in UTF-8. Use `word.chars()` to count Unicode scalar values and `word.bytes()` to count bytes.

```blasto
function main(): void {
    const word = "Café";
    console.log(word.chars());
    console.log(word.bytes());
}
```

```output
4
5
```

To turn `"Jo"` into `"JO"`, use `name.toUpperCase()`. For `"jo"`, use `name.toLowerCase()`. These functions change ASCII letters only. Call `name.trim()` to remove surrounding spaces. Use `name.replaceAll("_", " ")` to turn `"Blue_Sky"` into `"Blue Sky"`.

Use `name.length` to count characters and `items.length` to count items. Leave off the parentheses. Use `name.includes("Jo")`, `name.startsWith("Jo")` and `name.endsWith("Jo")` to check any part, the start and the end of a name. Use `items.includes(value)` to check for an exact item.

When the model writes `name.upper()`, [preview a compiler suggestion](https://blasto.dev/docs/#preview-a-compiler-suggestion) on a copy. For more examples, run `blasto doc --builtins`.

## Missing `of`

Use `of` between the item and the list, as in `for (const price of prices)`. For seats 1, 2 and 3, use `for (let seat = 1; seat < 4; seat++)`.

## Loop control

Use `continue;` to skip one turn or `break;` to stop the nearest loop. Both belong inside a `for` or `while` loop. Check for a closing brace that ends the loop too soon.

Seat 2 is taken. Skip it and print the two free seats.

```blasto
function main(): void {
    for (let seat = 1; seat < 4; seat++) {
        if (seat === 2) {
            continue;
        }
        console.log(seat);
    }
}
```

```output
1
3
```

## Test equality

Use one equals sign in `const seats = 4;` and three in `test(3 + 1 === 4);`. Write tests outside functions. Run `blasto test main.blasto` to check the answers.

## Missing expression

`?body` marks unfinished code. Replace it with a value or calculation. For example, if a function needs to count every guest and guide, use `guests + guides` when both parameters have the same integer type.

## Unknown field

A product can keep its name and price together in one object. If `tea.cost` fails, find `interface Product` in the file and check its field names. The [menu](https://github.com/blastoinc/blasto/blob/main/examples/products.blasto) calls this field `price`, so write `tea.price`.

## Unknown name

Check spelling and capitalization. Use the names from your source file. Declare a local value before using it. A helper function can appear anywhere in the file.

## Type mismatch

Blasto combines two strings with `+`. It never silently changes a number into a string. Want to print a number with a label? Use a template string.

```blasto
function main(): void {
    const number = 7;
    console.log(`Seat ${number}`);
}
```

```output
Seat 7
```

Compare the expected type with the one the compiler found. If a function expects a `u32` and you have a `u8` called `count`, pass `u32(count)`. A conversion fails if the value is outside the new type's range. See [checked conversions](language/syntax.md#checked-conversions).

If a function expects a `float`, write a decimal point, as in `2.0`. Convert a whole number with `float(count)`. See [numbers with a fraction](language/types.md#use-numbers-with-a-fraction).

## Reading JSON

Use `blasto check main.blasto --json`. A successful check prints `{"ok":true}`. For an error, `line` and `column` count from one in your source. An unknown location is `null`. The compiler uses the original names where possible.

With `--suggest`, a checked edit uses UTF-8 byte offsets starting at zero. Replace from `start` up to but excluding `end`. The source file stays unchanged.

A recognized error adds two optional strings, `hint` and `docs`. Both come from a fixed list. Existing fields such as `file` and `message` can still include local paths and names. Use the exit status and `code` to decide how to handle errors. Hints may be absent, including when the underlying compiler uses different wording.
