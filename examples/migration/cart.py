"""Check that the same cart gives the same total in PHP, Blasto and HTTP responses."""

import argparse
from http.client import HTTPConnection
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time

from compare import PHP_IMAGE, ROOT

PHP = ROOT / "examples/migration/cart.php"
BLASTO = PHP.with_suffix(".blasto")
CASES = [(5, 3), (5, 0), (0, 3), (7, 1), (4, 6)]
BAD_QUERIES = ("price=5", "price=5&price=6", "quantity=-1&price=5", "quantity=65536&price=5")


def local_port(url):
    match = re.fullmatch(r"http://127\.0\.0\.1:([1-9][0-9]{0,4})/?", url)
    if not match or int(match[1]) > 65535:
        raise argparse.ArgumentTypeError("Use http://127.0.0.1:PORT")
    return int(match[1])


def check_import(cli):
    result = json.loads(subprocess.check_output([cli, "import", "php", PHP, "--json"]))
    if result.get("schema") != "blasto.import.v1" or not result.get("ok"):
        raise SystemExit("Unexpected PHP import result")
    helper, rest = BLASTO.read_text().split("\n\n", 1)
    if result["source"] != helper + "\n\nfunction main(): void {}\n":
        raise SystemExit("The total function in cart.blasto no longer matches the PHP import")
    return result["source"].removesuffix("function main(): void {}\n"), rest


def repair_cart(cli, folder, helper, rest):
    # Break only the imported calculation in a temporary copy. Keep the web
    # handler and its tests intact and add a direct test for the chosen helper.
    program = folder / "cart.blasto"
    backup = program.with_suffix(".blasto.bak")
    reply = folder / "reply.json"
    extra = folder / "extra.tests"
    expected = helper + "test(total(5, 3) === 15);\n\n" + rest
    broken = expected.replace("price * quantity", "price + quantity", 1)
    program.write_bytes(broken.encode())
    request = json.loads(subprocess.check_output(
        [cli, "replay", program, "--function", "total", "--json"]))
    failure = request["failure"]
    if (request["id"] != "total.body" or request["expression"] != "price + quantity" or
            (failure["expr"], failure["got"], failure["want"]) != ("total(5, 3)", "8", "15")):
        raise SystemExit("Expected the imported helper to return 8 instead of 15")
    print("Reproduced the cart error on native and WASI. Three $5 items cost $8 instead of $15.")

    # The visible tests all use a price of 5. A different price catches a
    # suggestion that assumes every item costs 5. Neither reply calls a model.
    held_out = b"test(total(4, 4) === 16);\n"
    extra.write_bytes(held_out)
    proposal = {"id": request["id"], "rev": request["rev"]}
    fix = [cli, "fix", program, "--function", "total", "--reply", reply,
           "--hidden-tests", extra, "--apply", "--json"]
    reply.write_text(json.dumps({**proposal, "replace": "5 * quantity"}))
    rejected = subprocess.run(fix, stdout=subprocess.PIPE)
    if (rejected.returncode != 1 or json.loads(rejected.stdout)["code"] != "hidden_regression" or
            program.read_bytes() != broken.encode() or backup.exists() or extra.read_bytes() != held_out):
        raise SystemExit("Expected the extra test to block the incorrect fix without saving it")

    reply.write_text(json.dumps({**proposal, "replace": "price * quantity"}))
    report = json.loads(subprocess.check_output(fix))
    if (report["status"] != "verified" or not report["applied"] or report["model_called"] or
            report["id"] != "total.body" or report["rev"] != request["rev"] or
            report["targets"] != ["native", "wasm32-wasip1"] or report["tests"] != 3 or
            report["hidden_tests"] != 1 or extra.read_bytes() != held_out or
            program.read_bytes() != expected.encode() or backup.read_bytes() != broken.encode()):
        raise SystemExit("Expected only the calculation to change and the backup to keep the bug")
    print("Blocked the wrong fix and verified the correct one offline. Only the temporary copy changed.")
    return program


def php_totals(docker):
    # Run the committed sample and driver through stdin. This keeps the
    # container off the host filesystem, even with a private checkout.
    driver = """
        foreach (json_decode($argv[1]) as [$price, $quantity]) {
            echo total($price, $quantity), PHP_EOL;
        }
    """
    command = ["php", "--", json.dumps(CASES)]
    if docker:
        command = ["docker", "run", "--rm", "-i", "--network", "none", "--read-only",
                   "--cap-drop", "ALL", "--user", "65532:65532", PHP_IMAGE, *command]
    output = subprocess.check_output(command, input=PHP.read_text() + driver, text=True, timeout=180)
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


def check_chromium(bundle, script):
    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        raise SystemExit("Install Python Playwright and Chromium to use --chromium") from None

    # Give Chromium an in-memory origin. The temporary folder also holds
    # private repair evidence and must never become a public web directory.
    origin = "https://cart.test/"
    files = {
        origin: ("text/html", b"<!doctype html><title>Cart comparison</title>"),
        origin + "cart-browser.mjs": ("text/javascript", script.read_bytes()),
        origin + "blasto.mjs": ("text/javascript", (bundle / "blasto.mjs").read_bytes()),
        origin + "program.wasm": ("application/wasm", (bundle / "program.wasm").read_bytes()),
    }

    def respond(route):
        resource = files.get(route.request.url)
        if resource is None:
            route.abort()
        else:
            kind, body = resource
            route.fulfill(content_type=kind, body=body)

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            executable_path=shutil.which("chromium") or shutil.which("google-chrome"),
            args=["--disable-background-networking", "--disable-dev-shm-usage"])
        try:
            page = browser.new_page(service_workers="block")
            page.route("**/*", respond)
            page.goto(origin, timeout=10000)
            return page.evaluate("""async cases => {
                const { checkCart } = await import('./cart-browser.mjs')
                const { Blasto } = await import('./blasto.mjs')
                return await checkCart(await Blasto.load(), cases)
            }""", CASES)
        finally:
            browser.close()


def check_browser(cli, source, helper, folder, totals, chromium):
    # Extract the calculation from the actual candidate. Never copy the
    # server route, the CLI or a saved answer into the browser program.
    calculation, separator, _ = source.read_text().partition("\n\n")
    if calculation + separator != helper:
        raise SystemExit("Browser calculation differs from the PHP import")
    program = folder / "total.blasto"
    program.write_bytes((calculation + separator + "function main(): void {}\n").encode())
    bundle = folder / "browser"
    subprocess.run([cli, "build", program, "--release", "--emit=browser",
                    "--function", "total", "-o", bundle], check=True, timeout=90)
    script = PHP.with_name("cart-browser.mjs")
    result = subprocess.check_output(["node", script, bundle], text=True,
                                     input=json.dumps(CASES), timeout=15)
    if json.loads(result) != totals:
        raise SystemExit("Browser module totals differ from PHP")
    print(f"Browser module in Node matched PHP for {len(CASES)} carts")
    if chromium:
        if check_chromium(bundle, script) != totals:
            raise SystemExit("Chromium totals differ from PHP")
        print(f"Chromium matched PHP for {len(CASES)} carts")


def check_http(label, port, totals):
    for query in BAD_QUERIES:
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


def check_worker(wrangler, build, folder, totals):
    bundle = folder / "worker"
    subprocess.run([*build, "--emit=worker", "-o", bundle], check=True)
    # Have Wrangler choose an unused port, so an existing server cannot pass
    # the tests in place of the newly built Worker.
    cmd = [wrangler, "dev", "--local", "--port", "0", "--config", bundle / "wrangler.jsonc"]
    env = {**os.environ, "WRANGLER_SEND_METRICS": "false", "WRANGLER_HIDE_BANNER": "true"}
    log = folder / "wrangler.log"
    with log.open("w") as out, subprocess.Popen(cmd, stdout=out, env=env) as child:
        try:
            deadline = time.monotonic() + 30
            while child.poll() is None and time.monotonic() < deadline:
                match = re.search(rb"Ready on (http://127\.0\.0\.1:\d+)\s", log.read_bytes())
                if match:
                    check_http("Worker", local_port(match[1].decode()), totals)
                    return
                time.sleep(0.2)
            raise SystemExit("Wrangler did not report a local Worker within 30 seconds")
        finally:
            child.terminate()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", default="blasto", help="path to the Blasto compiler")
    parser.add_argument("--docker-php", action="store_true", help="use the pinned PHP image")
    parser.add_argument("--repair", action="store_true", help="test an offline repair in a temporary cart")
    parser.add_argument("--chromium", action="store_true",
                        help="also check the browser module in Chromium with Playwright")
    worker = parser.add_mutually_exclusive_group()
    worker.add_argument("--worker", type=local_port, help="local Wrangler URL, e.g. http://127.0.0.1:8844")
    worker.add_argument("--wrangler", help="path to Wrangler to build and test a fresh local Worker")
    args = parser.parse_args()
    if args.repair and args.worker:
        parser.error("Use --wrangler to build a Worker from the repaired copy")
    helper, rest = check_import(args.blasto)
    totals = php_totals(args.docker_php)
    with tempfile.TemporaryDirectory() as temp:
        source = repair_cart(args.blasto, Path(temp), helper, rest) if args.repair else BLASTO
        native = Path(temp) / "cart"
        wasm = Path(temp) / "cart.wasm"
        server = Path(temp) / "server"
        build = [args.blasto, "build", source, "--release"]
        subprocess.run([*build, "-o", native], check=True)
        check_cli("Native", [native], totals)
        subprocess.run([*build, "--target", "wasm32-wasip1", "-o", wasm], check=True)
        check_cli("WASI", ["node", "--no-warnings", ROOT / "tests/wasi.mjs", wasm], totals)
        check_browser(args.blasto, source, helper, Path(temp), totals, args.chromium)
        subprocess.run([*build, "--emit=server", "-o", server], check=True)
        with subprocess.Popen([server, "--port", "0"], stdout=subprocess.PIPE, text=True) as child:
            try:
                url = child.stdout.readline().strip().removeprefix("Listening on ")
                check_http("Native HTTP", local_port(url), totals)
            finally:
                child.terminate()
        if args.wrangler:
            check_worker(args.wrangler, build, Path(temp), totals)
    if args.worker:
        check_http("Worker", args.worker, totals)


if __name__ == "__main__":
    main()
