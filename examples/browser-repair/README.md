# Turn a browser failure into a Blasto test

Three guests and one staff member need four seats. The page shows three. Save the numbers from a failing Selenium or Playwright assertion as `failure.json`.

```json
{"function":"seats","inputs":[3,1],"expected":4,"actual":3}
```

Use a trusted local program and a build of the **latest development checkout** with Node.js 22+ and the Rust `wasm32-wasip1` target. Run these commands from this example directory. Build the CLI first with `cargo build --release --locked` at the repository root.

```sh
BLASTO=../../target/release/blasto
python3 browser-repair.py seats.blasto failure.json --blasto "$BLASTO" --function seats --out request.json
python3 browser-repair.py seats.blasto failure.json --blasto "$BLASTO" --function seats --reply reply.json --out candidate.blasto
diff -u seats.blasto candidate.blasto
```

The first command adds one test to a disposable copy. The original tests must pass. The new test must fail with the reported numbers on native and WebAssembly builds. Blasto then writes a request for one calculation. Its revision includes the temporary test.

The second command checks a saved suggestion offline. It adds guests and staff together. No AI runs in this example. Review the difference and **run your original browser test against the candidate**. The script leaves your program and tests untouched. It cannot fix a broken selector, a failed login or a layout problem.

To request one fresh suggestion from a trusted local Ollama server, replace `--reply reply.json` with `--model MODEL_ID`. Choose an unused output path. The server receives the helper signature, calculation and failing example. Confirm the model runs locally before using it. Some servers can forward requests.

## Save a failure from Python

In a Selenium test, read the visible seat count and write only the failing numbers. Keep names, cookies, URLs, page contents and logs out of this file.

```python
import json
from pathlib import Path
from selenium.webdriver.common.by import By

actual = int(driver.find_element(By.ID, "count").text)
if actual != 4:
    report = {"function": "seats", "inputs": [3, 1], "expected": 4, "actual": actual}
    with Path("failure.json").open("x", encoding="utf-8") as file:
        json.dump(report, file)
assert actual == 4
```

Use public examples only. A report can contain exactly one function name, one to eight inputs, the expected answer and the observed answer. All numbers are whole numbers from 0 through 4294967295. The program must be a regular file up to 64 KiB. Reports are limited to 2 KiB. Choose a helper that returns a single calculation with `--function`. The browser cannot select another helper or a command. Never run a program from an untrusted PR with this tool.

## Run the checks

```sh
python3 test-browser-repair.py "$BLASTO"
python3 test-browser-repair.py "$BLASTO" --browser
```

The second command also needs Python Playwright and Chromium or Chrome. It builds the example into WebAssembly, serves only that temporary fixture on localhost, and checks the same button in headless Chromium before and after the fix. Look for the original failure at three seats and a passing result at four.
