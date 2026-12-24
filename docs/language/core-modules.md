# Core modules

**Source preview.** A café keeps its menu in a file. The program that prints it needs to open the file, check the date and tidy the text. The core modules do these everyday jobs.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu in a file

Save this program as `menu.blasto`.

```text
import { readText, writeText } from "blasto:fs";

function main(): void {
    writeText("menu.txt", "Mint tea");
    console.log(readText("menu.txt"));
}
```

Run it.

```sh
target/release/blasto run menu.blasto
```

It prints the menu and leaves a new file named `menu.txt` in the same folder.

```text
Mint tea
```

No AI is involved.

## Choose a module

| Module | What it does | Native programs and servers | Cloudflare Workers |
| --- | --- | --- | --- |
| [`blasto:fs`](#files-and-folders) | Reads and saves files. | Rust's own `std::fs` | Not supported |
| [`blasto:path`](#file-paths) | Works with the names of files and folders. | Rust's own `std::path` | JavaScript with the same rules |
| [`blasto:env`](#settings-from-the-environment) | Reads settings from outside the program. | Rust's own `std::env` | Variables and secrets of the Worker |
| [`blasto:time`](#dates-and-time) | Tells the time and writes dates. | `chrono` | `Date` |
| [`blasto:json`](#json-text) | Finds a value in JSON and tidies the text. | `serde_json` | `JSON` |
| [`blasto:regex`](#search-with-a-pattern) | Finds and replaces text with a pattern. | `regex` | `RegExp` |
| [`blasto:url`](#web-addresses) | Takes a web address apart or builds one. | `url` | `URL` |
| [`blasto:compress`](#make-text-smaller) | Makes long text smaller. | `flate2` and `base64` | `CompressionStream` and `DecompressionStream` |
| [`blasto:process`](#other-programs) | Reads arguments, runs another program and sets the exit code. | Rust's own `std::process` | Not supported |
| [`blasto:sync`](#shared-values) | Keeps values that every part of a running program can use. | Rust's own `std::sync` | Not supported |
| [`blasto:csv`](#spreadsheets) | Reads and writes rows for a spreadsheet. | Blasto's own code | The same code |
| [`blasto:yaml`](#settings-in-yaml) | Reads and writes YAML files. | Blasto's own code | The same code |
| [`blasto:toml`](#settings-in-toml) | Reads and writes TOML files. | Blasto's own code | The same code |

`blasto:fs`, `blasto:path`, `blasto:env`, `blasto:process`, `blasto:sync`, `blasto:csv`, `blasto:yaml` and `blasto:toml` need no package, so a program that uses only those builds without a download. For the others, the first build downloads Rust packages and can take a few minutes.

Browser, CGI, assembly and non-desktop `--target` builds support only `blasto:csv`, `blasto:yaml` and `blasto:toml`. See [where modules work](stdlib.md#where-modules-work).

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
const menu = readText("menu.txt") ?? "Water";

if (const saved: string = readText("menu.txt")) {
    console.log(saved);
} else (const reason) {
    console.log(reason);
}
```

For a missing file, the reason is `no file or folder has this path`. Reasons never repeat a path, a name or your text.

Most of these functions return a `string`. A few answer a yes or no question with a `boolean`: `exists`, `has`, `validate` and `isMatch`. You can use one in an `if`.

```text
if (exists("menu.txt")) {
    console.log("The menu is ready.");
}
```

A backup for one of these is `true` or `false`, as in `exists("menu.txt") ?? false`.

### In your tests

A test should give the same answer on every computer. `blasto test` never opens a file, reads the clock, starts a program, shares a value or loads a package, so these calls fail there. Test your backup instead. These still work in tests: all of `blasto:path`, `blasto:csv`, `blasto:yaml` and `blasto:toml`, and `encode` and `decode` from `blasto:url`.

## Files and folders

Add a line to the end of a file, then list the folder.

```text
import { appendText, createDir, listDir } from "blasto:fs";

function main(): void {
    createDir("orders");
    appendText("orders/monday.txt", "One tea\n");
    console.log(listDir("orders"));
}
```

```text
["monday.txt"]
```

| Function | Result |
| --- | --- |
| `readBytes(path)` | Up to 1 MiB of raw bytes, including zeros. Use `Bytes.toBase64` to print them. |
| `readText(path)` | The text in the file. |
| `writeText(path, content)` | `OK`. It replaces the whole file or makes a new one. |
| `appendText(path, content)` | `OK`. It adds to the end of the file or makes a new one. |
| `exists(path)` | `true` if there is a file or folder with this path. |
| `removeFile(path)` | `OK`. The file is gone for good. It does not remove folders. |
| `createDir(path)` | `OK`. It also makes missing folders above it. A folder that already exists is fine. |
| `listDir(path)` | A JSON array with the names in the folder, in order. |

- A path such as `menu.txt` starts from the folder where you run the program.
- Text can be up to 1 MiB. `readText` fails for a longer file or for one that is not UTF-8 text, such as a photo.
- Do not let a visitor choose the path. They could read or replace any file the program can reach.
- Two programs that write the same file at once can lose text. Use a [database](sql.md) for shared data.
- A Cloudflare Worker has no disk. The compiler stops and points to the call. Use [`blasto:redis`](redis.md#use-it-in-a-cloudflare-worker) to save text there.

## File paths

Put a folder and a file name together.

```text
import { extension, join } from "blasto:path";

function main(): void {
    const menu = join("cafe", "menu.txt");
    console.log(menu);
    console.log(extension(menu));
}
```

```text
cafe/menu.txt
txt
```

| Function | Example | Result |
| --- | --- | --- |
| `join(base, child)` | `join("cafe", "menu.txt")` | `cafe/menu.txt` |
| `dirname(path)` | `dirname("cafe/menu.txt")` | `cafe` |
| `basename(path)` | `basename("cafe/menu.txt")` | `menu.txt` |
| `extension(path)` | `extension("cafe/menu.txt")` | `txt` |
| `normalize(path)` | `normalize("cafe/../menu.txt")` | `menu.txt` |

- These functions only change text. They never look at the disk.
- On Windows, a native program puts `\` between folders. A Worker always uses `/`.
- `dirname("menu.txt")` is `.`, which means the current folder. `extension("menu")` is empty.
- If `child` starts with `/`, `join` returns only `child`. A child such as `../secret.txt` leads out of the base folder. `join` does not make a visitor's path safe.

## Settings from the environment

An environment variable is a named value your computer or host keeps for the program.

```text
import { get } from "blasto:env";

function main(): void {
    console.log(get("CAFE_NAME") ?? "Our café");
}
```

Run it with a name.

```sh
CAFE_NAME='Corner Café' target/release/blasto run name.blasto
```

```text
Corner Café
```

| Function | Result |
| --- | --- |
| `get(name)` | The value. It fails if the variable is not set. |
| `has(name)` | `true` if the variable is set. |
| `currentDir()` | The folder where the program runs. Native programs and servers only. |

- In a Worker, `get` and `has` read the [variables](https://developers.cloudflare.com/workers/configuration/environment-variables/) and [secrets](https://developers.cloudflare.com/workers/configuration/secrets/) of that Worker. Only text counts. A binding such as a database is not text, so `has` returns `false` for it.
- A Worker has no folders. There, `currentDir()` always fails.
- Never print a secret or return it from a public route. To send a key to a web service, use [`bearerEnv`](http.md#use-a-key), which keeps the value out of your program.
- `blasto run` and `blasto serve` remove some well-known keys, such as `GITHUB_TOKEN`, before they start your program.

## Dates and time

Find out which day a date falls on.

```text
import { formatUtc, parseIso } from "blasto:time";

function main(): void {
    const day = parseIso("2026-12-25");
    console.log(formatUtc(day, "%A, %B %d"));
}
```

```text
Friday, December 25
```

`parseIso` turns the date into a count of milliseconds since the start of 1970. Computers often store a time this way. The count is text, so you can pass it straight to `formatUtc`.

| Function | Result |
| --- | --- |
| `nowIso()` | The time now, such as `2026-12-23T09:30:00.000Z`. |
| `nowUnixMs()` | The time now in milliseconds, such as `1798018200000`. |
| `formatUtc(unixMs, pattern)` | The date written your way. |
| `parseIso(isoText)` | The date in milliseconds. |
| `sleepMs(ms)` | `OK`, after a pause. `ms` is a `u32`, so write `sleepMs(500)` for half a second. |

Use these codes in a pattern. Other text stays as it is.

| Code | Meaning | Example |
| --- | --- | --- |
| `%Y` `%m` `%d` | Year, month and day | `2026` `12` `23` |
| `%H` `%M` `%S` | Hour, minute and second | `09` `30` `00` |
| `%A` `%a` | Day of the week | `Wednesday` `Wed` |
| `%B` `%b` | Name of the month | `December` `Dec` |
| `%%` | A percent sign | `%` |

- All times are in UTC, the world's shared clock. They do not follow your local time zone.
- `parseIso` reads a date such as `2026-12-23` or a full time such as `2026-12-23T09:30:00Z`. The end can also be an offset such as `-05:00`. A date that does not exist, such as February 30, fails.
- `sleepMs` waits up to 30 seconds in a program or Worker and up to 4 seconds in a server. A server thread can do nothing else while it waits.

## JSON text

JSON is a common way to write data as text. Read one value out of it with a pointer. A pointer is the way to the value, with a `/` before each step. Lists count from zero.

```text
import { get } from "blasto:json";

function main(): void {
    const menu = "{\"items\":[{\"name\":\"Mint tea\"}]}";
    console.log(get(menu, "/items/0/name"));
}
```

```text
Mint tea
```

| Function | Result |
| --- | --- |
| `get(jsonText, pointer)` | The value. Text comes back without quotes and anything else as JSON. |
| `pretty(jsonText)` | The same JSON on many lines, so it is easy to read. |
| `minify(jsonText)` | The same JSON without extra spaces. |
| `validate(jsonText)` | `true` if the text is valid JSON. |

- To fill an interface with checked types, use the built-in [`JSON.parse`](syntax.md#read-one-ticket-from-json). Use `get` when you need only one value.
- An empty pointer `""` means the whole text. In a name, write `~1` for `/` and `~0` for `~`.
- `get` fails instead of rounding a number that is too long. A Worker allows about 15 digits in a whole number and a native program about 19. Keep long IDs in quotes. `pretty` and `minify` never change a number.
- A Worker can write the same decimal in a shorter way, such as `1` for `1.0`.
- The text and the result can be up to 1 MiB.

## Search with a pattern

A pattern describes the text you are looking for. `[0-9]+` means one or more digits. People often call this a regular expression, or regex.

```text
import { find, replaceAll } from "blasto:regex";

function main(): void {
    const order = "Table 12 wants tea";
    console.log(find("[0-9]+", order));
    console.log(replaceAll("Table ([0-9]+)", order, "Seat $1"));
}
```

```text
12
Seat 12 wants tea
```

| Function | Result |
| --- | --- |
| `isMatch(pattern, text)` | `true` if any part of the text matches. |
| `find(pattern, text)` | The first part that matches. It fails if there is none. |
| `replaceAll(pattern, text, replacement)` | The text with every match replaced. |

- In a replacement, `$1` to `$9` stand for the parts of the pattern in parentheses and `$0` for the whole match. Write `$$` for a dollar sign, as in `$$5`.
- Write a backslash twice in a Blasto string, as in `"\\."` for a dot.
- Native programs and Workers use different search engines. Simple patterns work the same in both. In a native program, `\d` and `\w` also match digits and letters from other alphabets, so write `[0-9]` or `[a-z]` when you mean only those. Native programs reject patterns that look ahead, such as `(?=a)`.
- Keep the pattern fixed in your code. In a Worker, a pattern from a visitor can take a very long time.
- A pattern can have up to 4096 bytes. The text and the result can be up to 1 MiB.

## Web addresses

Some characters have a special meaning in a web address. Encode text before you add it to one.

```text
import { encode } from "blasto:url";

function main(): void {
    console.log("https://example.com/search?q=" + encode("tea & cake"));
}
```

```text
https://example.com/search?q=tea%20%26%20cake
```

| Function | Example | Result |
| --- | --- | --- |
| `parse(urlText)` | `parse("https://example.com/menu?day=fri")` | A JSON object with the parts |
| `encode(text)` | `encode("tea & cake")` | `tea%20%26%20cake` |
| `decode(text)` | `decode("tea%20%26%20cake")` | `tea & cake` |
| `join(base, relative)` | `join("https://example.com/menu/", "tea")` | `https://example.com/menu/tea` |

The object from `parse` always has the same five fields, and each one is text.

```json
{"scheme":"https","host":"example.com","port":"","path":"/menu","query":"day=fri"}
```

- `port` is empty when the address uses the usual port. `query` is empty when there is no `?`.
- `parse` leaves out a user name, a password and the part after `#`.
- `decode` keeps a `+` as it is. Some web forms use `+` for a space.
- `join` follows the rules of a browser link. If `relative` is a full address, the result is that address. Check the host with `parse` before you send a request to an address you did not write yourself.
- `parse` and `join` accept up to 8192 bytes for each address.

## Make text smaller

Gzip packs long text into less space. The packed data is not text, so Blasto writes it as base64, which uses only letters, digits and a few signs.

```text
import { gunzip, gzip } from "blasto:compress";

function main(): void {
    const small = gzip("tea tea tea tea tea tea tea tea");
    console.log(gunzip(small));
}
```

```text
tea tea tea tea tea tea tea tea
```

| Function | Result |
| --- | --- |
| `gzip(text)` | The packed data as base64. |
| `gunzip(base64Data)` | The original text. |

- Short text can get longer. Gzip helps most with long text that repeats itself.
- Text can be up to 1 MiB before packing. `gunzip` stops when the result passes that size, so a small input cannot fill the memory.
- A Worker and a native program can pack the same text in different ways. Each can unpack what the other made. Compare the unpacked text, not the packed data.
- This does not hide the text. Anyone can unpack it.

## Other programs

A command-line program can read the words you type after its name. Save this one as `order.blasto`.

```text
import { args } from "blasto:process";

function main(): void {
    console.log(args());
}
```

Put your words after `--`.

```sh
target/release/blasto run order.blasto -- tea "carrot cake"
```

```text
["tea","carrot cake"]
```

It can also run another program and read the answer. This example needs [Git](https://git-scm.com/).

```text
import { exit, run } from "blasto:process";

function main(): void {
    if (const report = run("git", "[\"--version\"]")) {
        console.log(report);
    } else (const reason) {
        console.log(reason);
        exit(1);
    }
}
```

Your version of Git can differ.

```text
{"code":0,"stdout":"git version 2.50.1\n","stderr":""}
```

| Function | Result |
| --- | --- |
| `args()` | A JSON array with the arguments. The name of the program is not in it. |
| `run(program, argsJson)` | A JSON object with `code`, `stdout` and `stderr`. It waits for the other program to end. |
| `exit(code)` | None. The program ends here. `code` is a `u32` from 0 to 255. |

- Write the arguments for `run` as a JSON array of strings. Use `"[]"` for none.
- `stdout` holds what the other program printed and `stderr` holds its error messages. Each can be up to 1 MiB of UTF-8 text. If there is more, `run` stops the program and fails.
- By custom, code 0 means that all went well. `run` succeeds with any code, so check `code` yourself. It is `null` if the system stopped the program with a signal.
- `run` never uses a shell. A `*`, a `|` or a `$HOME` in an argument is only text. On Windows, `run` refuses `.bat` and `.cmd` files, since those need a shell.
- The other program gets no typed input. It can read the same environment variables as yours, including secrets.
- Do not let a visitor choose the program or its arguments. Do not put a password in an argument, since other people on the computer may see it.

### In a server

- `run` waits up to 4 seconds, then stops the other program and fails. A command-line program waits as long as it takes.
- `exit` always fails and the server keeps running. Otherwise one visit could stop the server for everyone.
- `args` returns the options of the server itself, such as `--port`.

## Shared values

A server can answer many visits. Count them in one place.

```text
import { add } from "blasto:sync";

@GET("/visits")
function visits(): string {
    return add("visits", 1);
}

function main(): void {
    console.log(visits());
    console.log(visits());
}
```

`blasto run` prints two counts.

```text
1
2
```

With `blasto serve`, each visit to `/visits` gets the next number. Two visits at the same moment never get the same one.

| Function | Result |
| --- | --- |
| `set(name, value)` | `OK`. It replaces an older value. |
| `get(name)` | The value. It fails if there is none. |
| `has(name)` | `true` if there is a value with this name. |
| `remove(name)` | `OK`, even if there was no value. |
| `add(name, amount)` | The new total. `amount` is an `i64`, so `-1` counts down. A new name starts from zero. |
| `swap(name, value)` | The value from before, or empty text if there was none. |

- Each call is one complete step. Between a `get` and a `set`, another visit can change the value. Use `add` or `swap` when that matters.
- `add` fails and keeps the old value if that is not a whole number or if the total does not fit in an `i64`.
- The values live in memory. They are gone when the program stops, and a second copy of the program has its own. Use [`blasto:redis`](redis.md) or a [database](sql.md) to keep them.
- A name can have up to 512 bytes and a value up to 1 MiB. The store holds up to 10,000 names. Do not make a new name for each visitor.
- Cloudflare runs many copies of a Worker and can stop any of them, so they share no memory. The compiler stops and points to the call.

## Spreadsheets

A spreadsheet can save its rows as a CSV file. Each line is a row, with commas between the cells. Read the prices of two drinks.

```blasto
import { parseRecords } from "blasto:csv";

interface Drink { name: string; price: string; }

function main(): void {
    const drinks: Drink[] = JSON.parse(parseRecords("name,price\n\"Tea, hot\",3\nMilk,2"));
    for (const drink of drinks) {
        console.log(drink.name, " costs ", drink.price);
    }
}
```

```output
Tea, hot costs 3
Milk costs 2
```

The first row names the columns. `parseRecords` gives JSON text, and `JSON.parse` turns it into your interface. Here the file is a short text. Use `readText("drinks.csv")` from `blasto:fs` to read a real one.

| Function | Result |
| --- | --- |
| `parse(csvText)` | A JSON list of rows, for `string[][]`. |
| `parseRecords(csvText)` | A JSON list of objects with the names from the first row. |
| `stringify(jsonText)` | CSV text from a list of rows. |
| `stringifyRecords(jsonText)` | CSV text from a list of objects, with their names in the first row. |

- **Every cell is text**, so `007` keeps its zeros. Convert a number with `u32(drink.price) ?? 0`.
- A cell with a comma, a quote or a line break goes in quotes. A quote inside it is written twice. `stringify` does this for you.
- Blank lines are skipped. Each row needs as many cells as the first one in `parseRecords`.
- Objects for `stringifyRecords` need the same field names. A cell can be text, a number, a boolean or `null`, which becomes an empty cell. A list or an object in a cell is an error.
- A spreadsheet can run a cell that starts with `=`, `+`, `-` or `@` as a formula. Check text from strangers before you save it for one.

## Settings in YAML

Many tools keep their settings in a YAML file, where spaces at the start of a line show what belongs together.

```blasto
import { parse, stringify } from "blasto:yaml";

interface Hours { opens: u32; closes: u32; }
interface Shop { name: string; hours: Hours; menu: string[]; }

function main(): void {
    const shop: Shop = JSON.parse(parse("name: Corner cafe\nhours:\n  opens: 7\n  closes: 19\nmenu: [Tea, Cake]"));
    console.log(shop.name, " opens at ", shop.hours.opens);
    console.log(stringify(JSON.stringify(shop)));
}
```

```output
Corner cafe opens at 7
name: Corner cafe
hours:
  opens: 7
  closes: 19
menu:
  - Tea
  - Cake
```

| Function | Result |
| --- | --- |
| `parse(yamlText)` | JSON text. An empty file gives `null`. |
| `stringify(jsonText)` | YAML text. Text that looks like something else gets quotes, such as `"007"` or `"yes"`. |

- Lists, objects, quoted text, `|` and `>` blocks and comments work. Comments are not kept.
- The rules are those of YAML 1.2, so `yes`, `no` and `on` are text. `007` is the number 7. Put quotes around a code like that.
- Anchors, aliases, tags, `?` names, directives and files with several documents are errors. So is a name used twice.

## Settings in TOML

A TOML file has one setting on each line. A name in square brackets starts a group.

```blasto
import { parse, stringify } from "blasto:toml";

interface Hours { opens: u32; closes: u32; }
interface Shop { name: string; hours: Hours; menu: string[]; }

function main(): void {
    const shop: Shop = JSON.parse(parse("name = 'Corner cafe'\nmenu = ['Tea', 'Cake']\n[hours]\nopens = 7\ncloses = 19"));
    console.log(shop.name, " opens at ", shop.hours.opens);
    console.log(stringify(JSON.stringify(shop)));
}
```

```output
Corner cafe opens at 7
name = "Corner cafe"
menu = ["Tea", "Cake"]

[hours]
opens = 7
closes = 19
```

| Function | Result |
| --- | --- |
| `parse(tomlText)` | JSON text with one object. |
| `stringify(jsonText)` | TOML text from one object. Simple settings come before groups. |

- All of TOML 1.0 works except `inf` and `nan`, which JSON cannot hold. A date becomes text.
- TOML has no `null`. `stringify` leaves out a field that is `null`, and a `null` in a list is an error.

In all three modules, the text and the result can each be up to 1 MiB and 64 levels deep. A reason names the line, as in `line 2: this name already has a value`. It never repeats your text. No text ends with a line break, so add one if a file needs it.

## Use them in a Cloudflare Worker

`blasto:fs`, `blasto:process` and `blasto:sync` do not work there. For the others, build the same file with `--emit=worker`. One visit can make up to 20 calls to standard modules. Every core call counts except `encode`, `decode` and the calls in `blasto:csv`, `blasto:yaml` and `blasto:toml`. See [how a Worker makes calls](http.md#use-it-in-a-cloudflare-worker).

## Use names that look the same

Three modules here have a `get`: `blasto:env`, `blasto:json` and `blasto:sync`. Others share `has`, `join`, `parse` or `stringify`. `blasto:http` and `blasto:redis` have a `get` too. Import each one in its own file and give your helper a clear name.

```text
import { get } from "blasto:env";

export function cafeName(): string {
    return get("CAFE_NAME") ?? "Our café";
}
```
