# Run the ticket desk on shared hosting

Select five tickets. Your browser shows **Two rows**. Click **Ask for a price** and the server replies **$20**. With CGI (Common Gateway Interface), your host starts the Blasto program only when you ask for a price. It sends back the answer and exits. You don't need to run your own server.

**Source preview after 0.4.0.** Tested with Apache on Linux. Hosting plans vary, including plans that use cPanel. Check with your host before you upload anything.

## Ask the host first

> Can I run my own compiled CGI executable in cgi-bin? Will a request to /cgi-bin/tickets.cgi/quote pass /quote through PATH_INFO? What operating system, processor, system libraries and file permissions should I build for?

A host that supports only PHP or FastCGI may not allow this. Build on a compatible machine. For example, a macOS executable won't run on a Linux host. This preview builds for the computer running the compiler.

## Make the upload folder

From the [repository](https://github.com/blasto333/blasto) root, use Rust 1.88+, Cargo, a native linker, rustup and Python 3.9+. Check that the development CLI lists `cgi` and `--emit=browser`.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto --help
python3 examples/browser/cgi/build.py
```

The [builder](build.py) writes six files in `target/ticket-site`. To rebuild, choose a fresh folder with `--output target/ticket-site-2`. Python, Rust and Blasto stay on your build machine.

The builder runs [page.blasto](../page.blasto) with `true` to create `public/index.html`. That selects `/cgi-bin/tickets.cgi/quote` as the price address. The same [JavaScript](../public/cart.js) reads the address from the page on every host.

| What to upload | Where to put it |
| --- | --- |
| Contents of `public/`, including `seat-kit/` | The document root of an empty test site, often `public_html/` |
| `cgi-bin/tickets.cgi` | The host's executable CGI folder for that site |

## Try it with cPanel

1. Choose a **test site** that has its own document root. Open **File Manager** and check the folder your host assigned. This example assumes the page is at the site root and CGI uses `/cgi-bin/`. Keep any existing site intact.
2. Upload the program as a binary to the designated CGI folder. Use **Permissions** to give the program the execute permission your host specifies. The web server must be able to read the public files and traverse each parent folder, including the path to the CGI program. Use the directory read and execute permissions your provider recommends. Never give everyone write access. Keep your `.blasto` source, credentials and build tools off the public site.
3. Visit `/cgi-bin/tickets.cgi/quote?quantity=5` on the test site. Expect `{"dollars":20}`. If the browser downloads the executable, remove it from that location and ask the host to enable CGI. For an error, check the web server log and confirm permissions, executable compatibility and `PATH_INFO`.
4. Upload the public files. Open the site and try five tickets. If the page loads but the seats don't appear, check that the server sends `.mjs` as JavaScript and `.wasm` as `application/wasm`.

If your site rewrites URLs, keep the original path and query intact for CGI. For example, `/cgi-bin/tickets.cgi/quote?quantity=5` must reach the program with `/quote` as `PATH_INFO` and `quantity=5` as `QUERY_STRING`. If the host supplies `REQUEST_URI`, Blasto checks that it matches the script, route and query. A mismatch returns HTTP 400.

## Build just the server

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=cgi --release -o target/tickets.cgi
```

The source always ends in `.blasto`. Without `-o`, this build creates `target/blasto/release/quote.cgi`. The executable accepts the same typed GET routes as the [standalone server](../proxy/). An empty path selects `/`. A request for five tickets supplies `/quote` and `quantity=5`. The server passes the query unchanged. The program reads no request body and never runs the source file's `main`.

CGI starts a new process for every request. Use short calculations, set resource limits on the host and measure your workload. For steady traffic on a server you control, try [Apache or Nginx with a running Blasto server](../proxy/). This example handles no payments and stores no customer information.
