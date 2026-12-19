# Serve a Blasto app with Apache or Nginx

Open the ticket desk and select five tickets. The browser shows **Two rows**. Click **Ask for a price** to see **$20**.

Apache or Nginx serves the page. It sends just the price request to a Blasto program running on the same computer. This is called a *reverse proxy*. The program stays running between requests. No special Blasto module is required.

**Development checkout after 0.4.0.** These are local Linux examples. They listen on `127.0.0.1` and use their own configuration files. Use an ordinary user account. Leave the system web server settings alone.

## Start Blasto

[Build the browser files](../#build-the-browser-files) first. The page build runs [page.blasto](../page.blasto) with `false`, so the browser asks for prices at `/quote`. If you edit the page, regenerate the HTML from the repository root.

```sh
target/release/blasto run examples/browser/page.blasto -- false > examples/browser/public/index.html
```

From the repository root, start the price server in one terminal.

```sh
target/release/blasto build examples/browser/server/quote.blasto --emit=server --release -o target/ticket-server
./target/ticket-server --port 3000
```

Check it in another terminal.

```sh
curl -sS 'http://127.0.0.1:3000/quote?quantity=5'
```

Expect `{"dollars":20}`. Choose **one** web server below. Start from the repository root in the second terminal. Stop each running program with Ctrl+C.

## Nginx

With Nginx 1.20 or newer, run the [local configuration](nginx.conf).

```sh
cd examples/browser
mkdir -p .run
nginx -e stderr -p "$PWD/" -c proxy/nginx.conf
```

Open [the Nginx ticket desk](http://127.0.0.1:8855/). The line `location = /quote` matches the price request and `proxy_pass` forwards the original query to port 3000.

## Apache

With Apache 2.4 on Debian or Ubuntu, run the [local configuration](apache.conf). It loads the proxy modules from `/usr/lib/apache2/modules`.

```sh
cd examples/browser
mkdir -p .run
apache2 -d "$PWD" -f proxy/apache.conf -X
```

Open [the Apache ticket desk](http://127.0.0.1:8856/). The `ProxyPassMatch` rule matches exactly `/quote`. The request goes to a fixed local destination and forward proxying is off.

## Check both setups

On Linux with both programs installed, stop the examples and run this from the repository root. The check uses ports 3000, 8855 and 8856. It also runs the [CGI upload folder](../cgi/) through Apache without starting a standalone price server.

```sh
python3 examples/browser/test-hosting.py --web-servers
```

Only serve the contents of `public/` as files. Keep the price program, logs, source and configuration outside that folder. These local examples use plain HTTP. For an internet-facing site, configure HTTPS, timeouts, request limits, process supervision and access controls for your host. Keep Blasto on loopback. If you can't run a permanent process, check whether your host supports [native CGI](../cgi/).
