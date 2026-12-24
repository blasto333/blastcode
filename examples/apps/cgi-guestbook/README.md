# Sign a guestbook

Enter a name and a short message. The next visitor sees your entry, even after the CGI process exits. Try typing `<hello>` to see the angle brackets displayed as text. A session cookie remembers a visit for the greeting. It grants no access.

## Build and run locally

Use the source preview, Rust 1.88 or later with Cargo and a native linker, and Python 3.11–3.13 on Linux. Run these commands as a regular user from the repository root. The server exposes only the new public folder. Keep the data file outside it.

```sh
cargo build --release --locked
blasto="${CARGO_TARGET_DIR:-target}/release/blasto"
src=examples/apps/cgi-guestbook/src/main.blasto
"$blasto" check "$src"
"$blasto" test "$src"
book=$(mktemp -d)
mkdir -p "$book/public/cgi-bin"
export GUESTBOOK_FILE="$book/entries"
touch "$GUESTBOOK_FILE"
"$blasto" build "$src" --release --emit=cgi -o "$book/public/cgi-bin/book.cgi"
cd "$book/public"
python3 -m http.server --cgi --bind 127.0.0.1 8879
```

Open [the book](http://127.0.0.1:8879/cgi-bin/book.cgi) or use a second terminal.

```sh
curl -d 'name=Kim&message=Hello+world' http://127.0.0.1:8879/cgi-bin/book.cgi
curl http://127.0.0.1:8879/cgi-bin/book.cgi
```

Both replies contain `<li>Kim: Hello world</li>`. Stop with Ctrl+C. Python's CGI server is deprecated and intended only for local testing.

## Serve on Linux

Build on a matching host. The following examples use a dedicated local site, an existing service account named `www-data` and the shell variable `book` from above. Install the binary and create the empty file once.

```sh
sudo install -D -m 755 "$book/public/cgi-bin/book.cgi" /srv/guestbook/cgi-bin/book.cgi
sudo install -d -m 750 -o www-data -g www-data /var/lib/guestbook
sudo -u www-data touch /var/lib/guestbook/entries
```

Use one of these configurations. After reloading, open `/cgi-bin/book.cgi` on that site. The server must pass the standard CGI variables and POST body to the program.

### Apache 2.4

Enable `mod_cgid` (or `mod_cgi` with prefork), `mod_alias` and `mod_env`. Add this to the virtual host, then run `sudo apachectl configtest && sudo systemctl reload apache2`.

```apache
ScriptAlias /cgi-bin/ /srv/guestbook/cgi-bin/
<Directory "/srv/guestbook/cgi-bin">
    Require local
    SetEnv GUESTBOOK_FILE /var/lib/guestbook/entries
</Directory>
```

### nginx with fcgiwrap

Install fcgiwrap and run `sudo systemctl enable --now fcgiwrap.socket`. Check the socket path and user on your distribution. Add this location inside the server block, then run `sudo nginx -t && sudo systemctl reload nginx`.

```nginx
location = /cgi-bin/book.cgi {
    allow 127.0.0.1;
    deny all;
    include fastcgi_params;
    fastcgi_param SCRIPT_FILENAME /srv/guestbook/cgi-bin/book.cgi;
    fastcgi_param GUESTBOOK_FILE /var/lib/guestbook/entries;
    fastcgi_pass unix:/run/fcgiwrap.socket;
}
```

### lighttpd

Enable `mod_cgi` and `mod_setenv`. Use these settings for a dedicated loopback server. Run `sudo lighttpd -tt -f /etc/lighttpd/lighttpd.conf && sudo systemctl reload lighttpd`.

```lighttpd
server.bind = "127.0.0.1"
server.document-root = "/srv/guestbook"
$HTTP["url"] == "/cgi-bin/book.cgi" {
    cgi.assign = ( ".cgi" => "" )
    setenv.add-environment = ( "GUESTBOOK_FILE" => "/var/lib/guestbook/entries" )
}
```

## What gets saved

The [program](src/main.blasto) reads `REQUEST_METHOD`, `QUERY_STRING`, `CONTENT_LENGTH` and `HTTP_COOKIE`. Only a POST without a query can add a line. Use `application/x-www-form-urlencoded` with at most 8192 bytes. Names and messages must be nonblank single lines up to 32 and 160 characters respectively. The program stops accepting entries when the file reaches 4,000 characters. Archive it and create an empty file to start again.

Use this for a small trusted group. Simultaneous writes can race, refreshing a POST can repeat a message, and anyone with access can post. Add abuse controls and moderation before accepting public submissions.
