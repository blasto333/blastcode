"""Build a standalone copy of Market day from trusted local source."""
import argparse
import base64
import hashlib
from pathlib import Path
import subprocess

def encode(value):
    return base64.b64encode(value).decode("ascii")

def digest(text):
    return encode(hashlib.sha256(text.encode("utf-8")).digest())

def read(path):
    return Path(path).read_text(encoding="utf-8")

def replace_one(text, old, new):
    if text.count(old) != 1:
        raise ValueError("Check the page and script layout before bundling.")
    return text.replace(old, new)

def build(out):
    out.mkdir()
    kit = out / "kit"
    subprocess.run(["blasto", "build", "list.blasto", "--emit=browser", "--function",
                    "item", "--release", "-o", str(kit)], check=True)
    html = subprocess.check_output(["blasto", "run", "page.blasto"]).decode("utf-8").replace("\r\n", "\n")
    (out / "index.html").write_bytes(html.encode("utf-8"))
    css = read("style.css")
    script = read("app.mjs")
    for name, data in [("style.css", css), ("app.mjs", script)]:
        (out / name).write_bytes(data.encode("utf-8"))
    script = replace_one(script, "import { Blasto } from './kit/blasto.mjs'", read(kit / "blasto.mjs"))
    wasm = encode((kit / "program.wasm").read_bytes())
    script = replace_one(script, "await Blasto.load()",
                         f"await Blasto.load(new WebAssembly.Module(Uint8Array.from(atob('{wasm}'), c => c.charCodeAt(0))))")
    if "</script" in script.lower() or "</style" in css.lower():
        raise ValueError("Unexpected end tag in script or style")
    policy = (f"default-src 'none'; style-src 'sha256-{digest(css)}'; "
              f"script-src 'sha256-{digest(script)}' 'wasm-unsafe-eval'; "
              "form-action 'none'; base-uri 'none'; connect-src 'none'")
    html = replace_one(html, '<link rel="stylesheet" href="./style.css">',
                       f'<meta http-equiv="Content-Security-Policy" content="{policy}">\n  <style>{css}</style>')
    html = replace_one(html, '<script type="module" src="./app.mjs"></script>', f'<script type="module">{script}</script>')
    (out / "Blasto-Shopping-List.html").write_bytes(html.encode("utf-8"))

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=True)
    build(parser.parse_args().output)
