# hash.blasto

```blasto
import { sha256 } from "blasto:crypto";

/// Fingerprint a short note. The same text always gives the same hex.
function main(): void {
    console.log(sha256("Tea"));
}
```
