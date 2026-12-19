"""Verify notices against the local Cargo cache. Use --write after reviewing changes."""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "THIRD_PARTY_NOTICES.txt"

# Review nested licenses and source headers again before updating this list.
COMPILER = """
aho-corasick@1.1.5 memchr@2.8.4 regex@1.13.2 regex-automata@0.4.19
regex-syntax@0.8.12 streaming-iterator@0.1.9 tree-sitter@0.26.13
tree-sitter-language@0.1.7 tree-sitter-php@0.25.2
""".split()
OTHER = """
cc@1.15.0 equivalent@1.0.3 find-msvc-tools@0.1.18 foldhash@0.2.0
hashbrown@0.17.2 indexmap@2.15.0 itoa@1.0.19 proc-macro2@1.0.107
quote@1.0.47 serde@1.0.230 serde_core@1.0.230 serde_derive@1.0.230
serde_json@1.0.157 shlex@2.0.1 syn@3.0.10 unicode-ident@1.0.27 zmij@1.0.23
""".split()


def generate():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version=1"], cwd=ROOT))
    crates = {p["name"] + "@" + p["version"]: Path(p["manifest_path"]).parent
              for p in metadata["packages"] if p["id"] != metadata["resolve"]["root"]}
    if set(crates) != set(COMPILER + OTHER):
        raise SystemExit("Cargo dependencies changed. Review the new sources and notices.")
    dirs = {key.split("@")[0]: path for key, path in crates.items()}

    def read(name, file):
        return (dirs[name] / file).read_text(encoding="utf-8").strip()

    # The MIT texts have identical wording, with different line breaks.
    start = "Permission is hereby granted"
    terms = start + read("tree-sitter", "LICENSE").split(start, 1)[1]

    def mit(packages):
        groups = {}
        for key in packages:
            name, version = key.split("@")
            if name == "foldhash":
                continue
            file = "LICENSE-MIT" if (dirs[name] / "LICENSE-MIT").exists() else "LICENSE"
            header, sep, body = read(name, file).partition(start)
            if (sep + body).split() != terms.split():
                raise SystemExit("Review changed MIT terms for " + name)
            credit = header.removeprefix("The MIT License (MIT)").strip()
            if name == "find-msvc-tools":
                for source in ["src/com.rs", "src/winapi.rs"]:
                    credit += "\n" + read(name, source).splitlines()[0].removeprefix("// ")
            groups.setdefault(credit, []).append(f"{name} {version}")
        return "\n\n".join("\n".join(names + ([credit] if credit else []))
                           for credit, names in groups.items())

    # Tree-sitter bundles three ICU headers, without the dictionaries, timezone
    # database or double-conversion library listed later in the upstream license.
    icu = read("tree-sitter", "src/unicode/LICENSE")
    current = icu.split("---------------------", 1)[0].strip()
    older = icu[icu.index("1. ICU License"):icu.index("2. Chinese/Japanese")].strip()
    endian = read("tree-sitter", "src/portable/endian.h").split("\n\n", 1)[0]
    return "\n\n".join([
        "Blasto compiler — third-party notices",
        "The first two groups share the MIT terms below. Where available, this\n"
        "distribution uses the MIT option. Additional notices for Unicode data,\n"
        "bundled headers and the Zlib-licensed foldhash crate follow.",
        "Compiler dependencies", mit(COMPILER),
        "Build tools and other locked dependencies", mit(OTHER),
        "The MIT License (MIT)", terms,
        "Additional notices for compiler dependencies",
        "regex-syntax — Unicode tables", read("regex-syntax", "src/unicode_tables/LICENSE-UNICODE"),
        "tree-sitter — src/portable/endian.h", endian,
        "tree-sitter — ICU headers in src/unicode",
        """© 2016 and later: Unicode, Inc. and others.
License & terms of use: http://www.unicode.org/copyright.html

umachine.h and utf8.h
Copyright (C) 1999-2015, International Business Machines
Corporation and others.  All Rights Reserved.

utf16.h
Copyright (C) 1999-2012, International Business Machines
Corporation and others.  All Rights Reserved.""",
        current, older,
        "Additional notices for build tools and other locked dependencies",
        "unicode-ident — Unicode data", read("unicode-ident", "LICENSE-UNICODE"),
        "foldhash 0.2.0 — Zlib", read("foldhash", "LICENSE"),
    ]) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    expected = generate()
    if args.write:
        DEST.write_bytes(expected.encode("utf-8"))
    elif DEST.read_text(encoding="utf-8") != expected:
        raise SystemExit("Stale compiler notices. Review and run python3 packaging/notices.py --write")
    print("Verified third-party notices for all 26 locked dependencies.")
