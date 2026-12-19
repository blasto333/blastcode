"""Check that the same cart gives the same total in PHP, Blasto and HTTP responses."""

import argparse
from http.client import HTTPConnection
import json
from pathlib import Path
import re
import subprocess
import tempfile

from compare import PHP_IMAGE, ROOT

PHP = ROOT / "examples/migration/cart.php"
BLASTO = PHP.with_suffix(".blasto")
CASES = [(5, 3), (5, 0), (0, 3), (7, 1), (4, 6)]


def local_port(url):
    match = re.fullmatch(r"http://127\.0\.0\.1:([1-9][0-9]{0,4})/?", url)
    if not match or int(match[1]) > 65535:
        raise argparse.ArgumentTypeError("Use http://127.0.0.1:PORT")
    return int(match[1])


def check_import(cli):
    result = json.loads(subprocess.check_output([cli, "import", "php", PHP, "--json"]))
    if result.get("schema") != "blasto.import.v1" or not result.get("ok"):
        raise SystemExit("Unexpected PHP import result")
    helper = BLASTO.read_text().split("\n\n", 1)[0]
    if result["source"] != helper + "\n\nfn main() {}\n":
        raise SystemExit("The total function in cart.blasto no longer matches the PHP import")


def php_totals(docker):
    # Keep the input loop outside the file passed to the importer.
    driver = """
        require $argv[1];
        foreach (json_decode(stream_get_contents(STDIN)) as [$price, $quantity]) {
            echo total($price, $quantity), PHP_EOL;
        }
    """
    command = ["php", "-r", driver, PHP]
    if docker:
        command = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only",
                   "--cap-drop", "ALL", "--user", "65532:65532", "-v", f"{PHP}:/cart.php:ro",
                   PHP_IMAGE, "php", "-r", driver, "/cart.php"]
    output = subprocess.check_output(command, input=json.dumps(CASES), text=True)
    totals = output.splitlines()
    if totals != [str(price * quantity) for price, quantity in CASES]:
        raise SystemExit(f"Unexpected PHP totals: {totals}")
    return totals


def check_cli(label, command, totals):
    for (price, quantity), expected in zip(CASES, totals, strict=True):
        args = [*command, str(price), str(quantity)]
        output = subprocess.check_output(args, text=True)
        if output.splitlines() != [expected]:
            raise SystemExit(f"{label} {price} {quantity} returned {output!r}, expected {expected}")
    print(f"{label} matched PHP for {len(CASES)} carts")


def check_http(label, port, totals):
    for query in ("price=5", "price=5&price=6", "quantity=-1&price=5", "quantity=65536&price=5"):
        connection = HTTPConnection("127.0.0.1", port, timeout=5)
        try:
            connection.request("GET", "/cart?" + query)
            response = connection.getresponse()
            if response.status != 400 or json.load(response) != {"error": "invalid_request"}:
                raise SystemExit(f"{label} accepted an invalid query: {query}")
        finally:
            connection.close()

    for (price, quantity), expected in zip(CASES, totals, strict=True):
        path = f"/cart?price={price}&quantity={quantity}"
        # Connect directly to loopback without using a proxy or following redirects.
        connection = HTTPConnection("127.0.0.1", port, timeout=5)
        try:
            connection.request("GET", path)
            response = connection.getresponse()
            if response.status != 200 or response.headers.get_content_type() != "application/json":
                raise SystemExit(f"{label} {path} expected HTTP 200 with JSON, got {response.status}")
            body = json.load(response)
            if body != {"total": int(expected)} or type(body["total"]) is not int:
                raise SystemExit(f"{label} {path} returned {body!r}, expected total {expected}")
        finally:
            connection.close()
    print(f"{label} matched PHP for {len(CASES)} carts")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", default="blasto", help="path to the Blasto compiler")
    parser.add_argument("--docker-php", action="store_true", help="use the pinned PHP image")
    parser.add_argument("--worker", type=local_port, help="local Wrangler URL, e.g. http://127.0.0.1:8844")
    args = parser.parse_args()
    check_import(args.blasto)
    totals = php_totals(args.docker_php)
    with tempfile.TemporaryDirectory() as temp:
        native = Path(temp) / "cart"
        wasm = Path(temp) / "cart.wasm"
        server = Path(temp) / "server"
        build = [args.blasto, "build", BLASTO, "--release"]
        subprocess.run([*build, "-o", native], check=True)
        check_cli("Native", [native], totals)
        subprocess.run([*build, "--target", "wasm32-wasip1", "-o", wasm], check=True)
        check_cli("WASI", ["node", "--no-warnings", ROOT / "tests/wasi.mjs", wasm], totals)
        subprocess.run([*build, "--emit=server", "-o", server], check=True)
        with subprocess.Popen([server, "--port", "0"], stdout=subprocess.PIPE, text=True) as child:
            try:
                url = child.stdout.readline().strip().removeprefix("Listening on ")
                check_http("Native HTTP", local_port(url), totals)
            finally:
                child.terminate()
    if args.worker:
        check_http("Worker", args.worker, totals)


if __name__ == "__main__":
    main()
