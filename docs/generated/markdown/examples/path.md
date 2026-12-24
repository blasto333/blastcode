# path.blasto

```blasto
import { extension, join } from "blasto:path";

/// Build a menu path and read its extension.
function main(): void {
    const menu = join("cafe", "menu.txt");
    console.log(menu);
    console.log(extension(menu));
}
```
