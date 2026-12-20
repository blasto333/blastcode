import assert from "node:assert/strict";
import {
  existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
  rmSync, symlinkSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { importSource } from "../source.mjs";

assert.equal(process.argv.length, 3, "usage: node tests/source.mjs CLI");
const cli = process.argv[2];
const source = fileURLToPath(new URL("../examples/total.php", import.meta.url));
const expected = `function total(price: i64, quantity: i64): i64 {
    return price * quantity;
}

function main(): void {}
`;
assert.equal(importSource(cli, source), expected);

const cwd = mkdtempSync(join(tmpdir(), "blasto import-"));
try {
  const input = join(cwd, "cart & ticket.php");
  const original = readFileSync(source, "utf8");
  writeFileSync(input, original);
  assert.equal(importSource(cli, input), expected);
  assert.equal(readFileSync(input, "utf8"), original);
  assert.deepEqual(readdirSync(cwd), ["cart & ticket.php"]);

  // A file containing a statement must fail as a whole without executing it.
  const marker = join(cwd, "unexpected").replaceAll("\\", "/").replaceAll("'", "\\'");
  writeFileSync(input, original + "\nfile_put_contents('" + marker + "', 'ran');\n");
  assert.throws(() => importSource(cli, input), /PHP import stopped.*PHP line/);
  assert.equal(existsSync(join(cwd, "unexpected")), false);

  writeFileSync(input, original + "\nfunction broken(");
  assert.throws(() => importSource(cli, input), /PHP import stopped/);
  writeFileSync(input, Buffer.alloc(256 * 1024 + 1));
  assert.throws(() => importSource(cli, input), /256 KiB/);
  assert.throws(() => importSource(cli, input + ".txt"), /\.php/);
  const folder = join(cwd, "folder.php");
  mkdirSync(folder);
  assert.throws(() => importSource(cli, folder), /regular/);
  if (process.platform !== "win32") {
    const link = join(cwd, "link.php");
    symlinkSync(source, link);
    assert.throws(() => importSource(cli, link), /regular/);
  }
  console.log("PHP conversion, invalid files and unchanged inputs passed.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
