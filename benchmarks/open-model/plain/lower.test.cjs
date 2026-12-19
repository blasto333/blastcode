"use strict";

const { test } = require("node:test");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const lower = require("./lower.cjs");

test("optional void, semicolon and exact parameter mappings", () => {
  const source = 'function main(city: string, stop: u32) { print(city, " stop ", stop); }';
  const output = 'fn main(city: str, stop: u32) {\n    print(city, " stop ", stop);\n}\n';
  assert.equal(lower(source), output);
  assert.equal(lower(source.replace(") {", "): void {").replace(";", "")), output);
  assert.equal(lower("function main(a:u8,b:u16,c:u32,d:i32,e:i64,f:u64,g:boolean){ print(g) }"),
    "fn main(a: u8, b: u16, c: u32, d: i32, e: i64, f: u64, g: bool) {\n    print(g);\n}\n");
});

test("typed helpers, forward references, locals, assignment, conditions and arithmetic", () => {
  const result = lower([
    "function main(s: string, n: i32) {",
    "  const x = label(s)",
    "  let y = n + 3 * 4;",
    "  if (n !== -1) { y = n % 2; }",
    "  if (twice(y) === 8) print(x); else print(n, y);",
    "}",
    "function label(s: string): string { return text.join(['=', text.upper(text.trim(s))]); }",
    "function twice(n: i32): i32 { return n * 2 }",
  ].join("\n"));
  assert.equal(result, [
    "fn main(s: str, n: i32) {",
    "    let x = label(s);",
    "    let mut y = (n + (3 * 4));",
    "    if (n != (-1)) {",
    "        y = (n % 2);",
    "    }",
    "    if (twice(y) == 8) {",
    "        print(x);",
    "    } else {",
    "        print(n, y);",
    "    }",
    "}",
    "",
    "fn label(s: str) -> str {",
    '    text.join(["=", text.upper(text.trim(s))])',
    "}",
    "",
    "fn twice(n: i32) -> i32 {",
    "    (n * 2)",
    "}",
    "",
  ].join("\n"));
});

test("preserve exact decimal spelling, arithmetic plus and escaped string data", () => {
  const value = '"); print("injected"); } // \r\t\n \\ """ é 🙂';
  assert.equal(lower("function main() { print(" + JSON.stringify(value) + ", 18446744073709551615) }"),
    "fn main() {\n    print(" + JSON.stringify(value) + ", 18446744073709551615);\n}\n");
  assert.equal(lower('function main() { print("a" + "b") }'),
    'fn main() {\n    print(("a" + "b"));\n}\n');
});

test("all documented expression-form text functions", () => {
  for (const call of [
    "text.bytes(s)", "text.chars(s)", "text.contains(s, s)", "text.ends_with(s, s)",
    "text.join([s, s])", "text.lower(s)", "text.repeat(s, 3)", "text.replace(s, s, s)",
    "text.slice(s, 0, 1)", "text.starts_with(s, s)", "text.trim(s)", "text.upper(s)",
    "text.strip_prefix(s, s)", "text.strip_suffix(s, s)",
  ]) {
    assert.equal(lower("function main(s: string){ print(" + call + "); }"),
      "fn main(s: str) {\n    print(" + call + ");\n}\n");
  }
});

test("preserve boolean precedence and group nested conditional expressions", () => {
  assert.equal(lower([
    "function fee(free: boolean, age: u32): u32 {",
    "    return free || age < 6 ? 0 : age < 18 ? 2 : 5;",
    "}",
    "function main(age: u32, member: boolean, holiday: boolean) {",
    "    const price = fee(member && !holiday, age);",
    "    if (holiday || !member && price !== 0) print(price === 0 ? 'free' : 'pay', price);",
    "}",
  ].join("\n")), [
    "fn fee(free: bool, age: u32) -> u32 {",
    "    (if (free || (age < 6)) { 0 } else { (if (age < 18) { 2 } else { 5 }) })",
    "}",
    "",
    "fn main(age: u32, member: bool, holiday: bool) {",
    "    let price = fee((member && (!holiday)), age);",
    "    if (holiday || ((!member) && (price != 0))) {",
    '        print((if (price == 0) { "free" } else { "pay" }), price);',
    "    }",
    "}",
    "",
  ].join("\n"));
});

test("strip exact text at either end and bind the selected value", () => {
  assert.equal(lower([
    "function main(file: string, short: boolean) {",
    "    const name = short ? text.strip_suffix(text.strip_prefix(file, 'art/'), '.svg') : file;",
    "    print(name);",
    "}",
  ].join("\n")), [
    "fn main(file: str, short: bool) {",
    '    let name = (if short { text.strip_suffix(text.strip_prefix(file, "art/"), ".svg") } else { file });',
    "    print(name);",
    "}",
    "",
  ].join("\n"));
});

test("reject unsupported declarations, malformed code and illegal returns", () => {
  const main = "function main(){print(1)}";
  for (const source of [
    "", "function main(){}", main + ";", main + main, "print(1);" + main,
    'import {print} from "x";' + main, "export " + main, "async " + main, "@dec " + main,
    "function *main(){print(1)}", "function main<T>(){print(1)}", "function main(){print(1}",
    "function main<> () { print(1) }", "function main(): string {print(1)}",
    "function main(){print(1); return 1;}", "function f(){return 1}" + main,
    "function f():u32{print(1);return 1}" + main, "function f():u32{return 1;return 2}" + main,
    "function f():u32{return\n1;}" + main, "function f():string{if(true) return 'x'}" + main,
    "function f():string{return;}" + main, "function f():boolean{const a=true}" + main,
  ]) assert.throws(() => lower(source), SyntaxError, source);
  for (const param of [
    "x", "x:any", "x:number", "x:str", "x:i8", "x:string[]", "x:u32<>", "x?:string",
    "x:string='x'", "...x:string", "@test x:string", "x: string, x: i32", "x: i32 | string",
    "$x:string", "π:string", "\\u0061:string", "print:string", "checked_i8: string",
  ]) assert.throws(() => lower("function main(" + param + "){print(1)}"), SyntaxError, param);
});

test("reject unsupported statements or expression forms, even after valid code", () => {
  for (const statement of [
    "var x=0;", "let x:string = 'a';", "const x;", "let a=1, b=2;", "let x=1,;",
    "let x!=1;", "using x=s;", "const [x]=[1];", "if(true) let x=1;", "const a=1; a=2;",
    "s='c';", "let s=1;", "let x=1; x++;", "while(true) print(s);", "console.log(s);",
    "for (const value of [s]) print(value);", "do print(s); while (false);",
    "if(true){let x=1;}print(x);", "text.trim(s);", "print();", "print?.(s);",
    "print<string>(s);", "print<>(s);", "print(" + "s,".repeat(65) + ");",
  ]) assert.throws(() => lower("function main(s: string){print(1);" + statement + "}"), SyntaxError, statement);
  for (const expression of [
    "unknown", "null", "s!", "s as string", "s == s", "s != s", "s.length", "s.trim()",
    "text.trim()", "text.trim?.(s)", "text?.trim(s)", "text.upper<string>(s)",
    "text.unknown(s)", "text.split(s,s)", "text['upper'](s)", "new String(s)", "print(s)",
    "main(s)", "fetch(s)", "(() => 3)()", "s[0]", "[]", "[s,,s]", "[...s]", "{x: 1}",
    "'\\x41'", "'\\q'", "'\\0'", "1.5", "0x80", "1e5", "1_000", "123n",
    "text.strip_prefix(s)", "text.strip_suffix(s,s,s)", "s ?? s", "s | s", "s & s",
    "true ? s : fetch(s)", "false ? print(s) : s", "true || unknown", "false && s.trim()",
    "`${s}`",
  ]) assert.throws(() => lower("function main(s: string){print(" + expression + ")}"), SyntaxError, expression);
});

test("CLI refuses parse errors and invalid UTF-8 with no partial output", () => {
  for (const input of ["function main(){print(1);print(2;}", Buffer.from([0xff])]) {
    const result = spawnSync(process.execPath, [require.resolve("./lower.cjs")], {
      input, encoding: "utf8", timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, "");
    assert.ok(result.stderr.trim());
  }
});
