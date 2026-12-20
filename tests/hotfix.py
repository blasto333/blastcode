"""Exercise a live localhost trial with a real terminal and saved answers on Linux."""
from contextlib import contextmanager
import errno
from hashlib import sha256
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import subprocess
import sys
from tempfile import TemporaryDirectory
import time

SOURCE = b'''@GET("/seats")
function seats(guests: u8, staff: u8): u16 {
    return u16(guests);
}

@GET("/report")
function report(guests: u8, staff: u8): u16 {
    return seats(guests, staff);
}

test(seats(2, 1) === 3);
test(seats(3, 1) === 4);
function main(): void {}
'''
EXTRA = b"test(seats(4, 2) === 6);\n"
SEATS = "/seats?guests=3&staff=1"
REPORT = "/report?guests=3&staff=1"


def read_until(fd, marker, timeout=5):
    """Read through a status message, or to EOF for a rejected proposal."""
    deadline = time.monotonic() + timeout
    data = b""
    while marker is None or marker not in data:
        ready = select.select([fd], [], [], max(0, deadline - time.monotonic()))[0]
        assert ready, ("timed out waiting for", marker, data[-1500:])
        try:
            chunk = os.read(fd, 4096)
        except OSError as error:
            if error.errno != errno.EIO:  # Linux reports EIO on a closed PTY.
                raise
            chunk = b""
        if not chunk:
            assert marker is None, ("exited before", marker, data[-1500:])
            break
        data += chunk
    return data


@contextmanager
def server(cli, replacement=None, program=SOURCE):
    with TemporaryDirectory() as directory:
        root = Path(directory)
        source = root / "seats.blasto"
        extra = root / "extra.tests"
        reply = root / "reply.json"
        if replacement is None:
            examples = Path(__file__).resolve().parents[1] / "examples/repair"
            original = (examples / "seats.blasto").read_bytes()
            hidden = (examples / "seats.tests").read_bytes()
            proposal = (examples / "seats-reply.json").read_bytes()
        else:
            original, hidden = program, EXTRA
            proposal = json.dumps({"id": "seats.body", "rev": sha256(original).hexdigest(),
                                   "replace": replacement}).encode()
        source.write_bytes(original)
        extra.write_bytes(hidden)
        reply.write_bytes(proposal)
        cmd = [cli, "serve", source, "--live-hotfix", "--function", "seats",
               "--reply", reply, "--hidden-tests", extra, "--port", "0"]
        if replacement:
            cmd.extend(["--watch-ms", "500"])
        master, slave = pty.openpty()
        try:
            with subprocess.Popen(cmd, cwd=root, stdin=slave, stderr=slave,
                                  env={**os.environ, "TMPDIR": str(root)},
                                  stdout=subprocess.PIPE, start_new_session=True) as child:
                os.close(slave)
                slave = None
                try:
                    yield child, master
                    # The trial server can answer requests while the CLI is still
                    # unlinking its private Cargo tree. SIGKILL stops both, so
                    # require cleanup while the CLI still has a chance to finish.
                    deadline = time.monotonic() + 10
                    while list(root.glob(".blasto-*")):
                        if child.poll() is not None or time.monotonic() >= deadline:
                            raise AssertionError("Trial did not remove its private build directory")
                        time.sleep(0.02)
                finally:
                    # A failed assertion during compilation must also stop Cargo and rustc.
                    try:
                        os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
        finally:
            os.close(master)
            if slave is not None:
                os.close(slave)
        assert source.read_bytes() == original and extra.read_bytes() == hidden
        assert reply.read_bytes() == proposal and not source.with_suffix(".blasto.bak").exists()
        assert not list(root.glob(".blasto-*")), "Trial left a private build directory behind"


def exercise(cli, overflow):
    # Both answers pass the tests. Adding before widening can still overflow at runtime.
    replacement = "u16(guests + staff)" if overflow else None
    with server(cli, replacement) as (child, terminal):
        read_until(terminal, b"Hotfix ready for GET /seats", 180)
        announcement = read_until(child.stdout.fileno(), b"Listening on http://127.0.0.1:")
        if not announcement.endswith(b"\n"):
            announcement += read_until(child.stdout.fileno(), b"\n")
        match = re.search(rb"^Listening on http://127\.0\.0\.1:([1-9]\d{0,4})$", announcement, re.M)
        assert match and int(match[1]) <= 65535, announcement
        port = int(match[1])

        def command(text, message):
            os.write(terminal, text.encode() + b"\n")
            read_until(terminal, message)

        def check(path, value, status=200):
            connection = HTTPConnection("127.0.0.1", port, timeout=5)
            try:
                connection.request("GET", path)
                response = connection.getresponse()
                body = json.load(response)
                expected = {"result": value} if status == 200 else {"error": value}
                assert (response.status, body) == (status, expected), (path, response.status, body)
            finally:
                connection.close()

        for _ in range(20):
            check(SEATS, 3)
        check("/approve", "not_found", 404)
        command("approve", b"Trial started.")
        if overflow:
            check(REPORT, 3)
        check("/seats?guests=3", "invalid_request", 400)
        for _ in range(19):
            check(SEATS, 3)
        check("/seats?guests=3&staff=-1", "invalid_request", 400)
        command("promote", b"Promotion blocked.")
        check(SEATS, 4)
        read_until(terminal, b"Trial passed once.")
        check(SEATS, 3)
        command("promote", b"Promoted.")
        check(SEATS, 4)
        if overflow:
            check(REPORT, 3)
            check("/seats?guests=255&staff=1", 255)
            log = read_until(terminal, b"Automatic rollback.")
            events = [json.loads(line) for line in log.splitlines() if line.startswith(b"{")]
            assert events == [{"schema": "blasto.watch.v1", "event": "panic", "handler": "seats"}]
            assert b"panicked at" not in log and b"guests=" not in log
        else:
            command("rollback", b"Rolled back.")
        for _ in range(20):
            check(SEATS, 3)


def main():
    cli = Path(sys.argv[1]).resolve(strict=True)
    # The expression-only repair format cannot describe changes to records.
    program = b"interface Ticket { seats: u8; }\n" + SOURCE
    with server(cli, "u16(guests) + u16(staff)", program) as (child, terminal):
        log = read_until(terminal, None, 10)
        assert child.wait(timeout=5) > 0 and b"files with interfaces" in log, log[-1500:]
        assert b"Listening on" not in child.stdout.read()
    # A constant staff count passes the two visible examples and fails the extra one.
    with server(cli, "u16(guests) + 1") as (child, terminal):
        log = read_until(terminal, None, 60)
        assert child.wait(timeout=5) > 0 and b"hidden" in log.lower(), log[-1500:]
        assert b"Listening on" not in child.stdout.read()
    exercise(cli, overflow=False)
    exercise(cli, overflow=True)
    print("Verified protected trial, route isolation, promotion, manual and automatic rollback.")


if __name__ == "__main__":
    main()
