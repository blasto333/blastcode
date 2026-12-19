"""Build the ticket desk for a host that supports native CGI programs."""

import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

DESK = Path(__file__).resolve().parents[1]
ROOT = DESK.parents[1]


def require_new(path):
    if path.exists() or path.is_symlink():
        raise FileExistsError(f"Output already exists. Choose a new folder: {path}")


def build(blasto, output):
    require_new(output)
    source = DESK / "public"
    cart = (source / "cart.js").read_text(encoding="utf-8")
    anchor = 'const quotePath = "/quote";'
    if cart.count(anchor) != 1:
        raise ValueError("Expected exactly one quotePath declaration in cart.js")
    cart = cart.replace(anchor, 'const quotePath = "/cgi-bin/tickets.cgi/quote";')

    # Stage on the same filesystem so the finished site appears in one rename.
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        site = Path(temp) / "site"
        public = site / "public"
        cgi = site / "cgi-bin"
        public.mkdir(parents=True)
        cgi.mkdir()
        for name in ("index.html", "desk.css"):
            shutil.copyfile(source / name, public / name)
        (public / "cart.js").write_text(cart, encoding="utf-8")

        subprocess.run([
            blasto, "build", DESK / "client/rows.blasto", "--emit=browser",
            "--function", "seating", "--release", "-o", public / "seat-kit",
        ], check=True)
        subprocess.run([
            blasto, "build", DESK / "server/quote.blasto", "--emit=cgi",
            "--release", "-o", cgi / "tickets.cgi",
        ], check=True)

        require_new(output)
        site.rename(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=ROOT / "target/release/blasto")
    parser.add_argument("--output", type=Path, default=ROOT / "target/ticket-site")
    args = parser.parse_args()
    try:
        build(args.blasto, args.output)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Could not build the ticket desk. {error}\n")
    print(f"Built the ticket desk in {args.output}")


if __name__ == "__main__":
    main()
