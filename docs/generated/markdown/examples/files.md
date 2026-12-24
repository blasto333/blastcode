# files.blasto

```blasto
import { readText, writeText } from "blasto:fs";

/// Save a menu, then read it back.
function main(): void {
    writeText("menu.txt", "Mint tea");
    console.log(readText("menu.txt"));
}
```
