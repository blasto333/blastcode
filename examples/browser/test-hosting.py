"""Compare the ticket pages and upload folder, then optionally test Apache and Nginx."""
import argparse
from contextlib import contextmanager
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

DESK = Path(__file__).resolve().parent
CGI = "/cgi-bin/tickets.cgi"


def check_pages(cli, root):
    page = DESK / "page.blasto"
    wasm = root / "page.wasm"
    runner = DESK.parents[1] / "tests/wasi.mjs"
    target = ["--target", "wasm32-wasip1"]
    # Run the page's escaping tests on both targets before comparing complete pages.
    for flags in ([], target):
        subprocess.run([cli, "test", page, *flags], check=True)
    subprocess.run([cli, "build", page, "--release", *target, "-o", wasm], check=True)

    pages = {}
    for prefix, flag in [("", "false"), (CGI, "true")]:
        html = subprocess.check_output([cli, "run", page, "--release", "--", flag], timeout=60)
        assert html == subprocess.check_output(["node", "--no-warnings", runner, wasm, flag], timeout=10)
        assert html.count(b'id="request"') == 1
        assert f'<code id="request">{prefix}/quote</code>'.encode() in html
        pages[prefix] = html
    assert pages[CGI].replace(f"{CGI}/quote".encode(), b"/quote", 1) == pages[""]
    print("Native and WASI pages match. Only the price route changes for CGI.")
    return pages


def check_package(cli, site, pages):
    build = [sys.executable, DESK / "cgi/build.py", "--blasto", cli, "--output", site]
    subprocess.run(build, check=True)
    assert {p.relative_to(site).as_posix() for p in site.rglob("*") if p.is_file()} == {
        "public/index.html", "public/desk.css", "public/cart.js",
        "public/seat-kit/blasto.mjs", "public/seat-kit/program.wasm", "cgi-bin/tickets.cgi",
    }
    assert (site / "public/index.html").read_bytes() == pages[CGI]
    assert (site / "public/cart.js").read_bytes() == (DESK / "public/cart.js").read_bytes()
    assert subprocess.run(build, capture_output=True).returncode != 0
    env = {"REQUEST_METHOD": "GET", "SCRIPT_NAME": CGI, "PATH_INFO": "/quote",
           "QUERY_STRING": "quantity=5", "REQUEST_URI": CGI + "/quote?quantity=5"}
    result = subprocess.check_output([site / "cgi-bin/tickets.cgi"], env=env, timeout=5)
    headers, body = result.split(b"\r\n\r\n")
    assert headers.startswith(b"Status: 200 OK") and json.loads(body) == {"dollars": 20}
    print("Ticket upload folder and direct CGI call passed.")


@contextmanager
def running(command, port):
    with socket.socket() as sock:
        # Allow sockets from the previous test to finish closing, but never
        # send requests to an existing listener.
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        sock.bind(("127.0.0.1", port))
        sock.listen()
    # Apache signals its process group on shutdown. Give each server its own.
    with subprocess.Popen(command, start_new_session=True) as child:
        try:
            for _ in range(100):
                if child.poll() is not None:
                    raise RuntimeError(f"{command[0]} exited before listening")
                try:
                    socket.create_connection(("127.0.0.1", port), timeout=1).close()
                    break
                except ConnectionRefusedError:
                    time.sleep(0.05)
            else:
                raise TimeoutError(command[0])
            yield
        finally:
            child.terminate()
            try:
                child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                child.kill()


def request(port, path, method="GET"):
    connection = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        connection.request(method, path)
        reply = connection.getresponse()
        return reply.status, reply.headers, reply.read()
    finally:
        connection.close()


def check_http(port, pages, prefix=""):
    for path, mime in [("/", "text/html"), ("/cart.js", "text/javascript"),
                       ("/seat-kit/blasto.mjs", "text/javascript"),
                       ("/seat-kit/program.wasm", "application/wasm")]:
        status, headers, body = request(port, path)
        assert status == 200 and headers.get_content_type() == mime, (port, path, status)
        if path == "/":
            assert body == pages[prefix]
        if path == "/cart.js":
            assert body == (DESK / "public/cart.js").read_bytes()
    for path in ["/page.blasto", "/client/rows.blasto", "/server/quote.blasto",
                 "/build/program.wasm", "/proxy/apache.conf", "/.run/apache.log"]:
        assert request(port, path)[0] in (403, 404), path
    for method, query, status, expected in [
        ("GET", "quantity=3", 200, {"dollars": 15}),
        ("GET", "quantity=5", 200, {"dollars": 20}),
        ("GET", "quantity=9", 400, {"error": "invalid_request"}),
        ("GET", "quantity=3&price=0", 400, {"error": "invalid_request"}),
        ("GET", "quantity=3&quantity=4", 400, {"error": "invalid_request"}),
        ("POST", "quantity=5", 405, {"error": "method_not_allowed"}),
    ]:
        actual, headers, body = request(port, prefix + "/quote?" + query, method)
        assert actual == status and json.loads(body) == expected, (port, query, actual, body)
        assert headers["Cache-Control"] == "no-store"
        if status == 405:
            assert headers["Allow"] == "GET"


def check_servers(cli, root, site, modules, pages):
    if os.geteuid() == 0:
        raise SystemExit("Run the local examples as an ordinary user.")
    config = DESK / "proxy"
    apache = ["apache2", "-C", f'Define MODULES "{modules}"', "-f", config / "apache.conf"]
    (site / ".run").mkdir()
    with running([*apache, "-DFOREGROUND", "-d", site, "-C", f'Define TICKET_SITE "{site}"'], 8856):
        check_http(8856, pages, CGI)
    print("Apache CGI passed without a running Blasto server.")

    proxy = root / "proxy"
    shutil.copytree(site / "public", proxy / "public")
    (proxy / "public/index.html").write_bytes(pages[""])
    (proxy / ".run").mkdir()
    server = root / "ticket-server"
    subprocess.run([cli, "build", DESK / "server/quote.blasto", "--emit=server",
                    "--release", "-o", server], check=True)
    nginx = ["nginx", "-e", "stderr", "-p", str(proxy) + "/", "-c", config / "nginx.conf"]
    with running([server, "--port", "3000"], 3000):
        with running([*apache, "-X", "-d", proxy], 8856):
            check_http(8856, pages)
        with running(nginx, 8855):
            check_http(8855, pages)
    print("Standalone server passed behind Apache and Nginx.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=DESK.parents[1] / "target/release/blasto")
    parser.add_argument("--web-servers", action="store_true", help="also exercise Apache and Nginx on Linux")
    parser.add_argument("--modules", type=Path, default=Path("/usr/lib/apache2/modules"))
    args = parser.parse_args()
    with TemporaryDirectory(prefix="ticket desk ") as directory:
        root = Path(directory)
        site = root / "upload"
        pages = check_pages(args.blasto, root)
        check_package(args.blasto, site, pages)
        if args.web_servers:
            check_servers(args.blasto, root, site, args.modules, pages)
