"""Verify the local cart keeps serving the last good build during a reload (Linux)."""
from http.client import HTTPConnection
import json
import os
from pathlib import Path
from queue import Queue
import signal
import socket
import subprocess
import sys
import time
from tempfile import TemporaryDirectory
from threading import Thread

import cart


def no_http_controls(port):
    for method, path in [("GET", "/reload"), ("POST", "/reload"), ("POST", "/cart?price=5&quantity=3")]:
        connection = HTTPConnection("127.0.0.1", port, timeout=5)
        try:
            connection.request(method, path)
            response = connection.getresponse()
            assert response.status in (404, 405, 501), (method, path, response.status)
        finally:
            connection.close()


def reject_unexpected_requests(port):
    for headers in [{"Host": "example.test"}, {"Content-Length": "1"}, {"Transfer-Encoding": "chunked"}]:
        connection = HTTPConnection("127.0.0.1", port, timeout=5)
        try:
            connection.request("GET", "/cart?price=5&quantity=3", headers=headers)
            assert connection.getresponse().status == 400
        finally:
            connection.close()


def check_wider_price(port, accepted):
    # Prove that the running code changes, even though the five totals stay the same.
    connection = HTTPConnection("127.0.0.1", port, timeout=5)
    try:
        connection.request("GET", "/cart?price=65536&quantity=1")
        response = connection.getresponse()
        expected = (200, {"total": 65536}) if accepted else (400, {"error": "invalid_request"})
        assert (response.status, json.load(response)) == expected
    finally:
        connection.close()


def exercise(root, cli):
    original = cart.BLASTO.read_bytes()
    source = root / "cart.blasto"
    source.write_bytes(original)
    totals = [str(price * quantity) for price, quantity in cart.CASES]

    # Pause a real rebuild until we have queried the old cart. A fast compiler
    # could otherwise finish the reload before we make even one request.
    gate = root / "pause"
    waiting = root / "waiting"
    compiler = root / "blasto"
    compiler.write_text(f"""#!/usr/bin/env python3
import os, sys, time
from pathlib import Path
gate = Path({str(gate)!r})
if gate.exists():
    Path({str(waiting)!r}).touch()
    while gate.exists():
        time.sleep(0.02)
os.execv({cli!r}, [{cli!r}, *sys.argv[1:]])
""")
    compiler.chmod(0o700)

    command = [sys.executable, Path(__file__).with_name("cart_dev.py"), "--blasto", compiler,
               "--docker-php", "--port", "0", source]
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, start_new_session=True) as child:
        lines = Queue()

        def collect():
            for line in child.stdout:
                lines.put(line.rstrip())
            lines.put("Unexpected end of preview output")

        def send(command):
            print(command, file=child.stdin, flush=True)

        Thread(target=collect, daemon=True).start()
        try:
            address = lines.get(timeout=240)
            assert address.startswith("Listening on "), address
            port = cart.local_port(address.removeprefix("Listening on "))
            with socket.create_connection(("127.0.0.1", port), timeout=3):
                cart.check_http("Initial cart", port, totals)
            reject_unexpected_requests(port)
            no_http_controls(port)
            check_wider_price(port, False)
            assert source.read_bytes() == original

            source.unlink()
            for missing in (True, False):
                if not missing:
                    os.mkfifo(source)
                send("reload")
                assert lines.get(timeout=10) == "Checking cart."
                assert lines.get(timeout=10) == "Kept previous cart."
                cart.check_http("Missing file" if missing else "Pipe", port, totals)
            source.unlink()

            for name, expression in [
                ("Syntax error", b"price *"),
                ("Failed visible tests", b"price + quantity"),
                ("Failed independent comparisons", b"5 * quantity"),
                ("Invalid query accepted", b"quantity * price"),
                ("Stale edit", b"quantity * price"),
                ("Valid edit", b"quantity * price"),
            ]:
                edit = original.replace(b"price * quantity", expression, 1)
                if name == "Invalid query accepted":
                    edit = edit.replace(b"quantity: u16", b"quantity: u32")
                if name in ("Valid edit", "Stale edit"):
                    edit = edit.replace(b"price: u16", b"price: u32")
                assert edit != original
                source.write_bytes(edit)
                if name == "Stale edit":
                    gate.touch()
                send("reload")
                checking = lines.get(timeout=10)
                assert checking == "Checking cart.", checking
                if gate.exists():
                    deadline = time.monotonic() + 10
                    while not waiting.exists() and time.monotonic() < deadline:
                        time.sleep(0.02)
                    assert waiting.exists(), "The rebuild never reached the compiler"
                    cart.check_http("During rebuild", port, totals)
                    check_wider_price(port, False)
                    # Save another change while the first snapshot is still building.
                    edit = original.replace(b"price * quantity", b"price + quantity", 1)
                    source.write_bytes(edit)
                    gate.unlink()
                expected = "Loaded new cart." if name == "Valid edit" else "Kept previous cart."
                result = lines.get(timeout=120)
                assert result == expected, (name, result)
                cart.check_http(name, port, totals)
                check_wider_price(port, name == "Valid edit")
                assert source.read_bytes() == edit, "Reload changed the developer's file"

            # Replay the rejected and accepted answers on a separate copy of
            # the imported helper. Load exactly the verified bytes for the last trial.
            with TemporaryDirectory(dir=root) as work:
                repaired = cart.repair_cart(cli, Path(work), *cart.check_import(cli))
                source.write_bytes(repaired.read_bytes())
                send("reload")
                assert lines.get(timeout=10) == "Checking cart."
                assert lines.get(timeout=120) == "Loaded new cart."
                cart.check_http("Repaired cart", port, totals)
                check_wider_price(port, False)
                assert source.read_bytes() == repaired.read_bytes()

            send("quit")
            status = child.wait(timeout=10)
            assert status == 0, status
        finally:
            if child.poll() is None:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass


if __name__ == "__main__":
    if sys.platform != "linux":
        raise SystemExit("Run this process-group test on Linux")
    with TemporaryDirectory() as folder:
        exercise(Path(folder), str(Path(sys.argv[1]).resolve()))
    print("Verified uninterrupted service, rejected edits and a successful reload.")
