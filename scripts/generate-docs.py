#!/usr/bin/env python3
"""Build the committed documentation bundle from the compiler catalog."""

from __future__ import annotations

import argparse
import hashlib
import html
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUT = ROOT / "docs" / "generated"
EXAMPLES = ROOT / "examples" / "docs"
LANGUAGE = ROOT / "docs" / "language"

RUNNABLE = {
    "seats.blasto": "4\n",
    "loops.blasto": "9\n",
    "lists.blasto": "2\n",
    "records.blasto": "3\n",
    "enums.blasto": "Open\n",
    "html.blasto": "<p>Tea &amp; cake</p>\n",
    "json.blasto": "Tea\n",
    "missing.blasto": "Tea\n",
    "path.blasto": "cafe/menu.txt\ntxt\n",
    "url.blasto": "tea%20%26%20cake\ntea & cake\n",
    "hash.blasto": "017979e8299034d8c481af1f282eb32af0ca7e39553664ba27289257b01d49c1\n",
    "files.blasto": "Mint tea\n",
    "http.blasto": "Ask at the counter\n",
}

CHECK_ONLY = {"sql.blasto"}
DOC_TESTS = [
    "seats.blasto",
    "loops.blasto",
    "lists.blasto",
    "records.blasto",
    "enums.blasto",
    "html.blasto",
    "json.blasto",
    "missing.blasto",
]
WASI_EXAMPLES = [
    "seats.blasto",
    "loops.blasto",
    "lists.blasto",
    "records.blasto",
    "enums.blasto",
    "html.blasto",
    "json.blasto",
    "missing.blasto",
]


def run(cli: Path, args: list[str], cwd: Path | None = None, check: bool = True) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(
        [str(cli), *args],
        cwd=cwd or ROOT,
        text=True,
        capture_output=True,
        check=False,
    )
    if check and result.returncode != 0:
        raise SystemExit(
            f"{cli} {' '.join(args)} failed ({result.returncode})\n{result.stdout}{result.stderr}"
        )
    return result


def catalog(cli: Path) -> dict:
    data = json.loads(run(cli, ["doc", "--reference", "--json"]).stdout)
    if data.get("schema") != "blasto.reference.v1" or not data.get("ok"):
        raise SystemExit("compiler reference dump is missing schema blasto.reference.v1")
    return data


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def md_escape(text: str) -> str:
    return text.replace("|", "\\|")


def page(title: str, body: str) -> str:
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{html.escape(title)}</title>
  <style>
    body {{ font-family: sans-serif; line-height: 1.5; max-width: 52rem; margin: 2rem auto; padding: 0 1rem; color: #1b1b1b; }}
    code, pre {{ font-family: ui-monospace, monospace; }}
    pre {{ background: #f4f4f4; padding: 0.75rem; overflow: auto; }}
    table {{ border-collapse: collapse; width: 100%; }}
    th, td {{ border: 1px solid #ccc; padding: 0.35rem 0.5rem; text-align: left; vertical-align: top; }}
    nav a {{ margin-right: 0.75rem; }}
  </style>
</head>
<body>
  <nav>
    <a href="index.html">Docs</a>
    <a href="stdlib.html">Library</a>
    <a href="builtins.html">Builtins</a>
    <a href="cli.html">CLI</a>
    <a href="errors.html">Errors</a>
    <a href="examples.html">Examples</a>
    <a href="../llms.txt">llms.txt</a>
  </nav>
  {body}
</body>
</html>
"""


def yes(value: bool) -> str:
    return "yes" if value else "no"


def generate(cli: Path, out: Path) -> None:
    data = catalog(cli)
    version = run(cli, ["--version"]).stdout.strip()
    if out.exists():
        shutil.rmtree(out)
    docs = out / "docs"
    modules_dir = docs / "modules"
    html_dir = out / "html"
    md_dir = out / "markdown"
    for folder in (docs, modules_dir, html_dir, md_dir):
        folder.mkdir(parents=True)

    builtins = {"ok": True, "schema": "blasto.builtins.v1", "functions": data["builtins"]}
    write(docs / "builtins.json", json.dumps(builtins, indent=2, ensure_ascii=False) + "\n")
    write(docs / "stdlib.json", json.dumps({"ok": True, "schema": "blasto.stdlib.v1", "modules": data["modules"]}, indent=2, ensure_ascii=False) + "\n")
    write(docs / "cli.json", json.dumps({"ok": True, "schema": "blasto.cli.v1", "commands": data["commands"]}, indent=2, ensure_ascii=False) + "\n")
    write(docs / "errors.json", json.dumps({"ok": True, "schema": "blasto.errors.v1", "errors": data["errors"]}, indent=2, ensure_ascii=False) + "\n")
    write(docs / "reference.json", json.dumps(data, indent=2, ensure_ascii=False) + "\n")

    matrix = ["# Target compatibility", "", "| Module | Native | Workers | WASI | Browser |", "| --- | --- | --- | --- | --- |"]
    stdlib_md = ["# Standard library", "", f"Generated from `{version}` with `blasto doc --stdlib`.", ""]
    llms_full = [
        f"# Blasto reference ({version})",
        "",
        "This file is generated. Rebuild it with `python3 scripts/generate-docs.py`.",
        "",
        "## Built-in functions",
        "",
    ]
    for item in data["builtins"]:
        llms_full.append(f"- `{item['name']}` → `{item['result']}`: {item['description']} Example: `{item['example']}`")
    llms_full += ["", "## Standard library", ""]

    for module in data["modules"]:
        slug = module["name"].split(":", 1)[1]
        example_name = {
            "path": "path.blasto",
            "url": "url.blasto",
            "crypto": "hash.blasto",
            "fs": "files.blasto",
            "http": "http.blasto",
            "sql": "sql.blasto",
        }.get(slug)
        payload = dict(module)
        if example_name:
            source = (EXAMPLES / example_name).read_text(encoding="utf-8")
            payload["example"] = {"file": f"examples/docs/{example_name}", "source": source}
        write(modules_dir / f"{slug}.json", json.dumps(payload, indent=2, ensure_ascii=False) + "\n")

        targets = module["targets"]
        matrix.append(
            f"| `{module['name']}` | {yes(targets['native'])} | {yes(targets['workers'])} | {yes(targets['wasi'])} | {yes(targets['browser'])} |"
        )
        stdlib_md += [f"## {module['name']}", "", module["summary"], "", f"Example: `{module.get('example', '')}`", "", f"Guide: `{module['guide']}`", ""]
        stdlib_md += ["| Function | Result | What it does |", "| --- | --- | --- |"]
        llms_full.append(f"### {module['name']}")
        llms_full.append("")
        llms_full.append(module["summary"])
        llms_full.append("")
        if module.get("example"):
            llms_full.append(f"Example: `{module['example']}`")
            llms_full.append("")
        for function in module["functions"]:
            stdlib_md.append(
                f"| `{md_escape(function['signature'])}` | `{function['result']}` | {md_escape(function['description'])} |"
            )
            llms_full.append(f"- `{function['signature']}`: {function['description']} Example: `{function['example']}`")
        stdlib_md.append("")
        llms_full.append("")

        module_md = [
            f"# {module['name']}",
            "",
            module["summary"],
            "",
            f"Example: `{module.get('example', '')}`",
            "",
            f"Native: {yes(targets['native'])}. Workers: {yes(targets['workers'])}. WASI: no. Browser: no.",
            "",
        ]
        for function in module["functions"]:
            module_md += [
                f"## {function['name']}",
                "",
                f"`{function['signature']}`",
                "",
                function["description"],
                "",
                f"Example: `{function['example']}`",
                "",
            ]
        write(md_dir / f"{slug}.md", "\n".join(module_md))
        rows = "".join(
            f"<tr><td><code>{html.escape(function['signature'])}</code></td><td>{html.escape(function['description'])}</td></tr>"
            for function in module["functions"]
        )
        write(
            html_dir / f"{slug}.html",
            page(
                module["name"],
                f"<h1>{html.escape(module['name'])}</h1><p>{html.escape(module['summary'])}</p>"
                f"<p>Example: <code>{html.escape(module.get('example', ''))}</code></p>"
                f"<table><thead><tr><th>Function</th><th>What it does</th></tr></thead><tbody>{rows}</tbody></table>",
            ),
        )

    write(md_dir / "stdlib.md", "\n".join(stdlib_md) + "\n")
    write(md_dir / "targets.md", "\n".join(matrix) + "\n")

    builtins_md = ["# Built-in functions", "", f"Generated from `{version}` with `blasto doc --builtins`.", ""]
    builtin_rows = []
    for item in data["builtins"]:
        builtins_md.append(f"- `{item['name']}`: {item['description']} Example: `{item['example']}`")
        builtin_rows.append(
            f"<tr><td><code>{html.escape(item['name'])}</code></td><td>{html.escape(item['description'])}</td><td><code>{html.escape(item['example'])}</code></td></tr>"
        )
    write(md_dir / "builtins.md", "\n".join(builtins_md) + "\n")

    cli_md = ["# Compiler commands", ""]
    cli_rows = []
    llms_full += ["## Compiler commands", ""]
    for item in data["commands"]:
        cli_md.append(f"- `{item['command']}` — {item['summary']}")
        if item.get("category"):
            cli_md.append(f"  Category: {item['category']}")
        for flag in item.get("flags") or []:
            cli_md.append(f"  - `{flag['name']}`: {flag['description']}")
        for example in item.get("examples") or []:
            cli_md.append(f"  Example: `{example}`")
        flags = ", ".join(f"<code>{html.escape(flag['name'])}</code>" for flag in item.get("flags") or [])
        examples = "<br>".join(f"<code>{html.escape(example)}</code>" for example in item.get("examples") or [])
        cli_rows.append(
            "<tr>"
            f"<td><code>{html.escape(item['command'])}</code></td>"
            f"<td>{html.escape(item.get('category', ''))}</td>"
            f"<td>{html.escape(item['summary'])}</td>"
            f"<td>{flags}</td>"
            f"<td>{examples}</td>"
            "</tr>"
        )
        llms_full.append(f"- `{item['command']}`: {item['summary']}")
        for example in item.get("examples") or []:
            llms_full.append(f"  Example: `{example}`")
    write(md_dir / "cli.md", "\n".join(cli_md) + "\n")

    errors_md = ["# Error codes", ""]
    error_rows = []
    llms_full += ["", "## Error codes", ""]
    for item in data["errors"]:
        errors_md.append(f"- `{item['code']}` — {item['description']}")
        if item.get("example"):
            errors_md.append(f"  Example: `{item['example']}`")
        example = html.escape(item.get("example", ""))
        error_rows.append(
            f"<tr><td><code>{html.escape(item['code'])}</code></td><td>{html.escape(item['description'])}</td><td><code>{example}</code></td></tr>"
        )
        llms_full.append(f"- `{item['code']}`: {item['description']}")
        if item.get("example"):
            llms_full.append(f"  Example: `{item['example']}`")
    write(md_dir / "errors.md", "\n".join(errors_md) + "\n")

    example_md = ["# Runnable examples", ""]
    example_rows = []
    llms_full += ["", "## Examples", ""]
    for path in sorted(EXAMPLES.glob("*.blasto")):
        source = path.read_text(encoding="utf-8")
        example_md += [f"## {path.name}", "", "```blasto", source.rstrip(), "```", ""]
        example_rows.append(f"<li><a href=\"#{html.escape(path.stem)}\">{html.escape(path.name)}</a></li>")
        llms_full += [f"### {path.name}", "", "```blasto", source.rstrip(), "```", ""]
        write(md_dir / "examples" / f"{path.stem}.md", f"# {path.name}\n\n```blasto\n{source}```\n")
    write(md_dir / "examples.md", "\n".join(example_md))

    index_links = "\n".join(
        f"- [{module['name']}](markdown/{module['name'].split(':', 1)[1]}.md)" for module in data["modules"]
    )
    write(
        out / "index.md",
        "\n".join(
            [
                "# Blasto documentation",
                "",
                f"Generated from `{version}`. Humans can open the HTML pages. Coding agents can start with `llms.txt`.",
                "",
                "- [Standard library](markdown/stdlib.md)",
                "- [Built-in functions](markdown/builtins.md)",
                "- [Compiler commands](markdown/cli.md)",
                "- [Error codes](markdown/errors.md)",
                "- [Target compatibility](markdown/targets.md)",
                "- [Examples](markdown/examples.md)",
                "- [Complete reference](llms-full.txt)",
                "",
                "## Modules",
                "",
                index_links,
                "",
            ]
        ),
    )

    html_modules = "".join(
        f"<li><a href=\"{html.escape(module['name'].split(':', 1)[1])}.html\">{html.escape(module['name'])}</a> — {html.escape(module['summary'])}</li>"
        for module in data["modules"]
    )
    write(
        html_dir / "index.html",
        page(
            "Blasto documentation",
            "<h1>Blasto documentation</h1>"
            f"<p>Generated from {html.escape(version)}. Read the language guide at <a href=\"https://blasto.dev/blasto/guide/\">https://blasto.dev/blasto/guide/</a>.</p>"
            "<ul>"
            "<li><a href=\"stdlib.html\">Standard library</a></li>"
            "<li><a href=\"builtins.html\">Built-in functions</a></li>"
            "<li><a href=\"cli.html\">Compiler commands</a></li>"
            "<li><a href=\"errors.html\">Error codes</a></li>"
            "<li><a href=\"examples.html\">Examples</a></li>"
            "</ul>"
            f"<h2>Modules</h2><ul>{html_modules}</ul>",
        ),
    )
    stdlib_html = "".join(
        f"<h2 id=\"{html.escape(module['name'].split(':', 1)[1])}\">{html.escape(module['name'])}</h2>"
        f"<p>{html.escape(module['summary'])}</p>"
        for module in data["modules"]
    )
    write(html_dir / "stdlib.html", page("Standard library", f"<h1>Standard library</h1>{stdlib_html}"))
    write(
        html_dir / "builtins.html",
        page(
            "Built-in functions",
            "<h1>Built-in functions</h1><table><thead><tr><th>Name</th><th>What it does</th><th>Example</th></tr></thead><tbody>"
            + "".join(builtin_rows)
            + "</tbody></table>",
        ),
    )
    write(
        html_dir / "cli.html",
        page(
            "Compiler commands",
            "<h1>Compiler commands</h1><table><thead><tr><th>Command</th><th>Category</th><th>What it does</th><th>Flags</th><th>Examples</th></tr></thead><tbody>"
            + "".join(cli_rows)
            + "</tbody></table>",
        ),
    )
    write(
        html_dir / "errors.html",
        page(
            "Error codes",
            "<h1>Error codes</h1><table><thead><tr><th>Code</th><th>Meaning</th><th>Example</th></tr></thead><tbody>"
            + "".join(error_rows)
            + "</tbody></table>",
        ),
    )
    example_html = []
    for path in sorted(EXAMPLES.glob("*.blasto")):
        source = path.read_text(encoding="utf-8")
        example_html.append(
            f"<h2 id=\"{html.escape(path.stem)}\">{html.escape(path.name)}</h2><pre>{html.escape(source)}</pre>"
        )
    write(html_dir / "examples.html", page("Examples", "<h1>Examples</h1>" + "".join(example_html)))

    llms = [
        "# Blasto",
        "",
        f"> Language and library reference generated from {version}.",
        "",
        "## Start here",
        "- [Complete reference](llms-full.txt)",
        "- [HTML index](html/index.html)",
        "- [Builtins JSON](docs/builtins.json)",
        "- [Standard library JSON](docs/stdlib.json)",
        "- [CLI JSON](docs/cli.json)",
        "- [Error codes JSON](docs/errors.json)",
        "",
        "## Modules",
    ]
    for module in data["modules"]:
        slug = module["name"].split(":", 1)[1]
        llms.append(f"- [{module['name']}](docs/modules/{slug}.json): {module['summary']}")
    llms += ["", "## Guides", ""]
    for path in sorted(LANGUAGE.glob("*.md")):
        llms.append(f"- [{path.stem}](../../language/{path.name})")
    write(out / "llms.txt", "\n".join(llms) + "\n")
    write(out / "llms-full.txt", "\n".join(llms_full) + "\n")

    manifest = []
    for path in sorted(out.rglob("*")):
        if path.is_file():
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            manifest.append(f"{digest}  {path.relative_to(out).as_posix()}")
    write(out / "MANIFEST.txt", "\n".join(manifest) + "\n")


def verify_examples(cli: Path, wasi: bool) -> None:
    sha = __import__("hashlib").sha256(b"Tea").hexdigest()
    expected = dict(RUNNABLE)
    expected["hash.blasto"] = sha + "\n"
    for name, output in expected.items():
        source = EXAMPLES / name
        run(cli, ["check", str(source)])
        with tempfile.TemporaryDirectory() as tmp:
            result = run(cli, ["run", str(source)], cwd=Path(tmp))
            if result.stdout.replace("\r\n", "\n") != output:
                raise SystemExit(f"{name} printed {result.stdout!r}, expected {output!r}")
    for name in CHECK_ONLY:
        run(cli, ["check", str(EXAMPLES / name)])
    for name in DOC_TESTS:
        run(cli, ["test", str(EXAMPLES / name), "--doc"])
        if wasi:
            run(cli, ["test", str(EXAMPLES / name), "--doc", "--target", "wasm32-wasip1"])
    if wasi:
        for name in WASI_EXAMPLES:
            run(cli, ["check", str(EXAMPLES / name)])


def compare(left: Path, right: Path) -> None:
    left_files = {path.relative_to(left).as_posix() for path in left.rglob("*") if path.is_file()}
    right_files = {path.relative_to(right).as_posix() for path in right.rglob("*") if path.is_file()}
    if left_files != right_files:
        missing = sorted(left_files - right_files)
        extra = sorted(right_files - left_files)
        raise SystemExit(f"generated docs drifted. missing={missing} extra={extra}")
    for rel in sorted(left_files):
        if (left / rel).read_bytes() != (right / rel).read_bytes():
            raise SystemExit(f"generated docs drifted at {rel}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", default=str(ROOT / "target" / "release" / "blasto"))
    parser.add_argument("--out", default=str(DEFAULT_OUT))
    parser.add_argument("--check", action="store_true", help="Fail if committed docs are stale")
    parser.add_argument("--skip-examples", action="store_true")
    parser.add_argument("--wasi", action="store_true")
    args = parser.parse_args()
    cli = Path(args.blasto).resolve()
    if not cli.exists():
        raise SystemExit(f"build the compiler first: {cli}")
    if not args.skip_examples:
        verify_examples(cli, args.wasi)
    out = Path(args.out)
    if args.check:
        with tempfile.TemporaryDirectory() as tmp:
            fresh = Path(tmp) / "generated"
            generate(cli, fresh)
            if not out.exists():
                raise SystemExit(f"missing committed docs at {out}")
            compare(fresh, out)
        print("generated docs are up to date")
        return
    generate(cli, out)
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
