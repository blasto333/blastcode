"""Preview a trusted cart on loopback. Only the terminal can request a reload."""

import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile
from threading import BoundedSemaphore, Lock, Thread

from cart import BAD_QUERIES, CASES, php_totals


def cart_request(binary, query):
    # Blasto owns parsing, calculation and JSON output. Pass no host secrets,
    # browser headers or terminal input to the one-request CGI process.
    result = subprocess.run(
        [binary], cwd=binary.parent, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
        env={"REQUEST_METHOD": "GET", "PATH_INFO": "/cart", "QUERY_STRING": query},
        check=True, timeout=3)
    headers, _, body = result.stdout.partition(b"\r\n\r\n")
    status = re.match(rb"Status: (200|400|500) ", headers)
    if not status or len(body) > 256:
        raise ValueError("The cart did not return a supported CGI status")
    return int(status[1]), json.loads(body)


def read_cart(source):
    # A file can vanish or change type during an editor's save. Never wait
    # for input from a pipe, follow a link or load an unbounded snapshot.
    limit = 1024 * 1024
    fd = os.open(source, os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW)
    with os.fdopen(fd, "rb") as stream:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise ValueError("Choose a regular .blasto file")
        data = stream.read(limit + 1)
        if len(data) > limit:
            raise ValueError("Cart preview files must be at most 1 MiB")
        return data


def build_cart(cli, source, folder, totals, lock):
    # Keep the active executable in place until one snapshot passes every check.
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        snapshot = Path(temp) / "cart.blasto"
        code = read_cart(source)
        snapshot.write_bytes(code)
        candidate = Path(temp) / "candidate.cgi"
        for command in [
            ["test", snapshot],
            ["test", snapshot, "--target", "wasm32-wasip1"],
            ["build", snapshot, "--emit=cgi", "-o", candidate],
        ]:
            subprocess.run([cli, *command], stdin=subprocess.DEVNULL, stdout=sys.stderr,
                           check=True, timeout=90)
        for (price, count), expected in zip(CASES, totals, strict=True):
            status, body = cart_request(candidate, f"price={price}&quantity={count}")
            if (status != 200 or body != {"total": int(expected)}
                    or type(body["total"]) is not int):
                raise ValueError(f"Cart with {count} at {price} each should cost {expected}")
        for query in BAD_QUERIES:
            if cart_request(candidate, query) != (400, {"error": "invalid_request"}):
                raise ValueError("The cart must reject invalid input")
        with lock:
            if read_cart(source) != code:
                raise ValueError("The source changed during the check. Try reload again.")
            candidate.replace(folder / "active.cgi")


class CartServer(ThreadingHTTPServer):
    # Browsers may preconnect with an idle socket. Bound the number of
    # handlers and let server_close wait for them before removing the binary.
    daemon_threads = False

    def __init__(self, port, folder):
        self.slots = BoundedSemaphore(8)
        self.lock = Lock()
        self.binary = folder / "active.cgi"
        super().__init__(("127.0.0.1", port), CartHandler)

    def process_request(self, request, address):
        if not self.slots.acquire(blocking=False):
            return self.shutdown_request(request)
        try:
            super().process_request(request, address)
        except BaseException:
            self.slots.release()
            raise

    def process_request_thread(self, request, address):
        try:
            super().process_request_thread(request, address)
        finally:
            self.slots.release()


class CartHandler(BaseHTTPRequestHandler):
    timeout = 5

    def log_message(self, *args):
        pass

    def do_GET(self):
        # Only the local cart query is supported. There is no HTTP control API.
        host = f"127.0.0.1:{self.server.server_port}"
        if (self.headers.get_all("Host") != [host] or "Transfer-Encoding" in self.headers
                or self.headers.get_all("Content-Length", []) not in ([], ["0"])):
            return self.send_error(400)
        if not re.fullmatch(r"GET /cart(?:\?[a-zA-Z0-9_=&-]{0,256})? HTTP/1\.[01]", self.requestline):
            return self.send_error(404)
        try:
            with self.server.lock:
                status, reply = cart_request(self.server.binary, self.path.partition("?")[2])
        except (OSError, subprocess.SubprocessError, ValueError):
            status, reply = 500, {"error": "cart_failed"}
        body = json.dumps(reply).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        self.wfile.write(body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="trusted copy of cart.blasto")
    parser.add_argument("--blasto", default="blasto")
    parser.add_argument("--docker-php", action="store_true", help="use the pinned PHP image")
    parser.add_argument("--port", type=int, default=3000)
    args = parser.parse_args()
    if os.name != "posix":
        parser.error("Run this preview on Linux or macOS")
    if args.source.suffix != ".blasto" or not args.source.is_file():
        parser.error("Choose a .blasto file")
    if not 0 <= args.port <= 65535:
        parser.error("Choose a port between 0 and 65535")
    totals = php_totals(args.docker_php)
    errors = (OSError, subprocess.SubprocessError, ValueError)
    with tempfile.TemporaryDirectory() as temp, CartServer(args.port, Path(temp)) as server:
        folder = Path(temp)
        try:
            build_cart(args.blasto, args.source, folder, totals, server.lock)
        except errors as error:
            raise SystemExit(f"No working cart yet. {error}") from error

        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            print(f"Listening on http://127.0.0.1:{server.server_port}", flush=True)
            print("Type reload to check your file, or quit to stop.", file=sys.stderr)
            for line in sys.stdin:
                command = line.strip()
                if command == "quit":
                    break
                if command != "reload":
                    print("Type reload or quit.", file=sys.stderr)
                    continue
                print("Checking cart.", flush=True)
                try:
                    build_cart(args.blasto, args.source, folder, totals, server.lock)
                except errors as error:
                    print(error, file=sys.stderr)
                    print("Kept previous cart.", flush=True)
                else:
                    print("Loaded new cart.", flush=True)
        except KeyboardInterrupt:
            pass
        finally:
            server.shutdown()
            thread.join()


if __name__ == "__main__":
    main()
