# Import a package

**Source preview.** A shop keeps the price of one bag in its own program. A shared package can hold that calculation so another program can use it too.

Save a package with `src/lib.blasto`:

```blasto
export function price(): u32 {
    return 6;
}
```

In your program, import the name:

```blasto
import { price } from "pkg:acme/prices@v1";

function main(): void {
    console.log(price());
}
```

```output
6
```

The path starts with `pkg:`. `acme` is the owner, `prices` is the repo and `v1` is the version. Blasto downloads the package once, saves the exact commit in `blasto.lock` and reuses that copy later. A second build can work offline.

`blasto:stripe` still means the Stripe module that comes with the compiler. A package named `pkg:org/stripe@v1` is a different import. One never silently replaces the other.

From the repository root, build the preview. For a local trial, put a git copy of the package in a mirror folder:

```sh
cargo build --release --locked
BLASTO_PKG_MIRROR=/path/to/mirror target/release/blasto run main.blasto
```

The last command prints `6`.

- Use letters, digits, `_` and `-` in the owner and repo. Add a version, tag, branch or commit after `@`.
- Add a subpath to load one file, as in `"pkg:acme/shop/prices@v1"`.
- Keep `main`, tests and routes in your entry file. The package is a library.
- A file in the package can import `./tax.blasto` from the same package, and it can import `blasto:` modules. It cannot leave the package folder.
- The same package builds as a native program and as a Cloudflare Worker when it uses Worker-safe modules.
- Set `BLASTO_PKG_CACHE` or `--pkg-cache` to choose the cache folder. Use `--pkg-offline` or `BLASTO_PKG_OFFLINE=1` to refuse a download.
- Parent paths, names that start with `-` and unknown versions are errors. The error does not repeat a rejected path.

Keep prompt generation, automated repairs and live hotfixes to single-file programs.
