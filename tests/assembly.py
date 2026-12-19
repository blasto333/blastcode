"""Check a fresh Blasto assembly listing against native and WASI output on x64 Linux."""
import argparse
from itertools import product
from pathlib import Path
import platform
import re
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
EXAMPLES = HERE.parent / "examples"
CART = EXAMPLES / "migration/cart.blasto"
DISCOUNT = EXAMPLES / "discount.blasto"


def check_listings(cli, folder):
    # Look for the Linux entry point and a marker of the selected ISA.
    # This checks emission only. It cannot validate linking or runtime behavior.
    for target, marker in [
        ("aarch64-unknown-linux-gnu", r"\b(?:stp|ldp)\s+x\d+,\s*x\d+"),
        ("riscv64gc-unknown-linux-gnu", r'\.attribute\s+\d+,\s*"rv64'),
    ]:
        listing = folder / (target + ".s")
        subprocess.run([cli, "build", CART, "--release", "--target", target,
                        "--emit=asm", "-o", listing], check=True, timeout=60, cwd=folder)
        text = listing.read_text()
        if not re.search(r"^main:", text, re.MULTILINE) or not re.search(marker, text):
            raise RuntimeError(f"Missing entry point or architecture marker for {target}")
        print(f"{target} assembly emitted. No linking or execution tested.")


def build(cli, folder, source):
    name = source.stem
    assembly = folder / (name + ".s")
    native = folder / (name + "-native")
    wasm = folder / (name + ".wasm")
    obj = folder / (name + ".o")
    assembled = folder / (name + "-assembled")
    for output, extra in [(assembly, ["--emit=asm"]), (native, []),
                          (wasm, ["--target", "wasm32-wasip1"])]:
        subprocess.run([cli, "build", source, "--release", *extra, "-o", output],
                       check=True, timeout=60, cwd=folder)
    # The listing already defines main. Use rustc only to link the assembled
    # object with the matching Rust standard library and startup code.
    link = folder / "link.rs"
    link.write_text("#![no_main]\n#![forbid(unsafe_code)]\n")
    subprocess.run(["cc", "-c", assembly, "-o", obj], check=True, timeout=30, cwd=folder)
    subprocess.run(["ar", "rcs", f"lib{name}.a", obj], check=True, timeout=30, cwd=folder)
    subprocess.run(["rustc", "--edition=2021", "-O", "-L", f"native={folder}",
                    "-l", f"static={name}", link, "-o", assembled],
                   check=True, timeout=60, cwd=folder)
    return [[native], [assembled], ["node", "--no-warnings", HERE / "wasi.mjs", wasm]]


def check(programs, args, stdout="", error=""):
    expected = (2 if error else 0, stdout, error)
    for cmd in programs:
        r = subprocess.run([*cmd, *args], timeout=10, capture_output=True, text=True)
        actual = (r.returncode, r.stdout, r.stderr)
        if actual != expected:
            raise RuntimeError(f"{cmd} {args} produced {actual}, expected {expected}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, required=True)
    parser.add_argument("--cross", action="store_true", help="also check ARM64 and RISC-V listings")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.error("This linking example is for x86-64 Linux")
    cli = args.blasto.resolve(strict=True)
    with TemporaryDirectory(prefix="Blasto assembly ") as path:
        folder = Path(path)
        if args.cross:
            check_listings(cli, folder)
        cart = build(cli, folder, CART)
        # Confirm the formula for fresh command-line inputs as well as the
        # largest valid pair. Both inputs must fit a u16.
        values = [0, 1, 2, 3, 5, 255, 256, 32768, 65534, 65535]
        for price, count in product(values, repeat=2):
            check(cart, [str(price), str(count)], f"{price * count}\n")
        for invalid in [[], ["", "1"], ["-1", "1"], ["65536", "1"]]:
            check(cart, invalid, error="expected argument price: u16\n")
        for invalid in [["5"], ["5", "65536"], ["5", "-1"], ["5", "two"]]:
            check(cart, invalid, error="expected argument quantity: u16\n")
        check(cart, ["5", "3", "1"], error="unexpected extra argument\n")
        check(build(cli, folder, DISCOUNT), [], "50\n3000000000\n")
    print("Native, reassembled and WASI builds matched on 100 orders, 9 invalid commands and 2 discounts.")


if __name__ == "__main__":
    main()
