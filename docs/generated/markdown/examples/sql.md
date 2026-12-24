# sql.blasto

```blasto
import { query } from "blasto:sql";

/// Read drinks from SQLite. The address stays in DATABASE_URL.
function main(): void {
    console.log(query("SELECT name FROM drinks", "[]"));
}
```
