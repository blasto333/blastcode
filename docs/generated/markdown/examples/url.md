# url.blasto

```blasto
import { decode, encode } from "blasto:url";

/// Encode a drink name for a web address, then decode it.
function main(): void {
    const encoded = encode("tea & cake");
    console.log(encoded);
    console.log(decode(encoded));
}
```
