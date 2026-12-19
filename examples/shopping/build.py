"""Build one self-contained shopping list from trusted local files."""
import argparse
import base64
import hashlib
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


def encode(value):
    return base64.b64encode(value).decode("ascii")


def digest(text):
    return encode(hashlib.sha256(text.encode("utf-8")).digest())


def read(path):
    return Path(path).read_text(encoding="utf-8")


def assets(kit):
    css = read("style.css")
    wasm = encode((kit / "program.wasm").read_bytes())
    script = "\n".join([
        read(kit / "blasto.mjs"),
        f"const wasmBase64 = '{wasm}'",
        read("app.mjs"),
    ])
    if "</script" in script.lower() or "</style" in css.lower():
        raise ValueError("Unexpected end tag in script or style")
    policy = (f"default-src 'none'; style-src 'sha256-{digest(css)}'; "
              f"script-src 'sha256-{digest(script)}' 'wasm-unsafe-eval'; "
              "form-action 'none'; base-uri 'none'; connect-src 'none'")
    return (f'<meta http-equiv="Content-Security-Policy" content="{policy}">\n'
            f'<style>{css}</style>\n<script type="module">{script}</script>\n')


def build(out):
    with TemporaryDirectory() as tmp:
        kit = Path(tmp) / "kit"
        page = Path(tmp) / "page"
        subprocess.run(["blasto", "build", "list.blasto", "--emit=browser", "--function",
                        "item", "--release", "-o", str(kit)], check=True)
        subprocess.run(["blasto", "build", "page.blasto", "-o", str(page)], check=True)
        head = subprocess.check_output([page, "true"])
        body = subprocess.check_output([page, "false"])
        html = head + assets(kit).encode("utf-8") + body
    out.mkdir()
    for name in ("Blasto-Shopping-List.html", "index.html"):
        (out / name).write_bytes(html)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    build(parser.parse_args().output)
