"""Exercise the next tap update without contacting GitHub or altering the live formula."""
import io
from pathlib import Path
import tarfile
import tempfile
from unittest.mock import patch

import source

commit = "a" * 40
archive = io.BytesIO()
with tarfile.open(fileobj=archive, mode="w:gz", pax_headers={"comment": commit}) as source_archive:
    source_archive.addfile(tarfile.TarInfo("Cargo.toml"))

with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    (root / "Formula").mkdir()
    formula = source.ROOT / "Formula/blasto.rb"
    (root / "Formula/blasto.rb").write_bytes(formula.read_bytes())
    (root / "Cargo.toml").write_text(
        '[package]\nversion = "999.0.0"\n[dependencies]\nexample = "1"\n'
    )
    with (patch.object(source, "ROOT", root),
          patch.object(source, "git", return_value=commit),
          patch.object(source, "urlopen", return_value=io.BytesIO(archive.getvalue()))):
        result = source.candidate("999.0.0", commit)

fetch = 'system "cargo", "fetch", "--locked"'
install = 'system "cargo", "install", *std_cargo_args, "--offline"'
assert result.count(fetch) == 1 and result.index(fetch) < result.index(install)
assert f'{source.BASE}{commit}.tar.gz' in result and 'version "999.0.0"' in result
assert 'system "#{bin}/blasto", "new", "hello"' in result
assert 'shell_output("#{bin}/blasto run hello/src/main.blasto")' in result
print("Next Homebrew formula fetches locked sources and tests the installed project template.")
