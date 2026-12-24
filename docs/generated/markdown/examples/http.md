# http.blasto

```blasto
import { get } from "blasto:http";

/// Fetch a menu. Keep a backup if the kitchen is closed.
function main(): void {
    const menu = get("http://127.0.0.1:9/menu.txt") ?? "Ask at the counter";
    console.log(menu);
}
```
