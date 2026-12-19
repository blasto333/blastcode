"use strict";

// Syntax experiment for the non-loop tasks. Parse a TypeScript-shaped program,
// never resolve modules or execute its JavaScript. Emit only after the whole
// tree matches the subset. Run blasto check on the result for type checking.
//
// Plain function declarations only. main may print and returns nothing.
// Helpers end with a single return. Signatures use string, boolean or one of
// the integer names below. Locals use const or let with inferred types.
// Expressions use Blasto integer arithmetic, boolean logic, strict comparisons,
// ternaries, fixed lists and direct calls to helpers or the text functions
// below. No JS coercions, string +, methods on values, loops or imports.
const ts = require("typescript");
const K = ts.SyntaxKind;
const integers = new Set(["u8", "u16", "u32", "i32", "i64", "u64"]);
const reserved = /^(?:fn|main|let|print|str|bool|true|false|if|else|(?:checked_)?[iu](?:8|16|32|64))$/;
// text.split requires a typed, growable list declaration in Blasto.
const methods = new Map(Object.entries({
  bytes: 1, chars: 1, contains: 2, ends_with: 2, join: 1, lower: 1,
  repeat: 2, replace: 3, slice: 3, starts_with: 2, strip_prefix: 2,
  strip_suffix: 2, trim: 1, upper: 1,
}));
const binary = new Map([
  [K.PlusToken, "+"], [K.MinusToken, "-"], [K.AsteriskToken, "*"],
  [K.SlashToken, "/"], [K.PercentToken, "%"],
  [K.EqualsEqualsEqualsToken, "=="], [K.ExclamationEqualsEqualsToken, "!="],
  [K.LessThanToken, "<"], [K.GreaterThanToken, ">"],
  [K.LessThanEqualsToken, "<="], [K.GreaterThanEqualsToken, ">="],
  [K.AmpersandAmpersandToken, "&&"], [K.BarBarToken, "||"],
]);

function lower(source) {
  const file = ts.createSourceFile("input.ts", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  function reject(node, reason = "unsupported syntax") {
    const pos = typeof node === "number" ? node : node.getStart(file);
    const { line, character } = file.getLineAndCharacterOfPosition(pos);
    throw new SyntaxError((line + 1) + ":" + (character + 1) + " " + reason);
  }
  const error = file.parseDiagnostics[0];
  if (error) reject(error.start, ts.flattenDiagnosticMessageText(error.messageText, " "));
  if (ts.getShebang(source)) reject(0);

  function identifier(node) {
    if (!ts.isIdentifier(node) || !/^[a-zA-Z_]\w*$/.test(node.text)
        || node.getText(file) !== node.text) reject(node, "expected a plain ASCII name");
    return node.text;
  }
  function name(node) {
    const n = identifier(node);
    if (reserved.test(n) || ts.identifierToKeywordKind(node) <= K.LastReservedWord)
      reject(node, "reserved name");
    return n;
  }
  function type(node) {
    if (node.kind === K.StringKeyword) return "str";
    if (node.kind === K.BooleanKeyword) return "bool";
    if (ts.isTypeReferenceNode(node) && !node.typeArguments) {
      const n = identifier(node.typeName);
      if (integers.has(n)) return n;
    }
    reject(node, "expected string, boolean or a supported integer type");
  }

  const functions = new Map();
  for (const fn of file.statements) {
    if (!ts.isFunctionDeclaration(fn) || !fn.name || !fn.body || fn.modifiers
        || fn.typeParameters || fn.asteriskToken) reject(fn, "expected a plain function");
    const id = identifier(fn.name) === "main" ? "main" : name(fn.name);
    if (functions.has(id)) reject(fn, "duplicate function");
    if (id === "main" ? fn.type && fn.type.kind !== K.VoidKeyword : !fn.type)
      reject(fn, "invalid function result type");
    functions.set(id, fn);
  }
  if (!functions.has("main")) reject(0, "missing main");
  let prints = 0;
  let items = 0;

  function call(node, scope, printing) {
    if (node.typeArguments || node.questionDotToken) reject(node);
    const head = node.expression;
    const count = node.arguments.length;
    let target;
    if (printing) {
      if (identifier(head) !== "print" || count < 1 || count > 64)
        reject(node, "expected print with 1 to 64 arguments");
      target = "print";
      prints++;
    } else if (ts.isPropertyAccessExpression(head)) {
      if (head.questionDotToken || identifier(head.expression) !== "text") reject(head);
      const method = identifier(head.name);
      if (methods.get(method) !== count) reject(head, "unknown text call or wrong arity");
      target = "text." + method;
    } else {
      target = name(head);
      if (functions.get(target)?.parameters.length !== count)
        reject(head, "unknown helper or wrong arity");
    }
    return target + "(" + node.arguments.map(a => expr(a, scope)).join(", ") + ")";
  }

  function expr(node, scope) {
    const emit = child => expr(child, scope);
    if (ts.isIdentifier(node)) {
      const n = name(node);
      if (!scope.has(n)) reject(node, "unknown variable");
      return n;
    }
    if (ts.isStringLiteral(node)) {
      // Encode the parsed value. Never splice the source token into Blasto.
      if (/\\(?![\\'"nrt])/.test(node.getText(file).replace(/\\\\/g, ""))
          || /[\x00-\x08\x0b\x0c\x0e-\x1f\ud800-\udfff]/u.test(node.text))
        reject(node, "unsupported string escape or character");
      return JSON.stringify(node.text);
    }
    if (ts.isNumericLiteral(node)) {
      const digits = node.getText(file); // node.text may have lost integer precision.
      if (!/^(?:0|[1-9][0-9]*)$/.test(digits)) reject(node, "expected a decimal integer");
      return digits;
    }
    if (node.kind === K.TrueKeyword || node.kind === K.FalseKeyword)
      return node.kind === K.TrueKeyword ? "true" : "false";
    if (ts.isParenthesizedExpression(node)) return "(" + emit(node.expression) + ")";
    if (ts.isPrefixUnaryExpression(node) && node.operator === K.MinusToken)
      return "(-" + emit(node.operand) + ")";
    if (ts.isPrefixUnaryExpression(node) && node.operator === K.ExclamationToken)
      return "(!" + emit(node.operand) + ")";
    if (ts.isConditionalExpression(node))
      return "(if " + emit(node.condition) + " { " + emit(node.whenTrue)
        + " } else { " + emit(node.whenFalse) + " })";
    if (ts.isBinaryExpression(node)) {
      const op = binary.get(node.operatorToken.kind);
      if (!op) reject(node.operatorToken, "unsupported operator");
      return "(" + emit(node.left) + " " + op + " " + emit(node.right) + ")";
    }
    if (ts.isCallExpression(node)) return call(node, scope, false);
    if (ts.isArrayLiteralExpression(node)) {
      items += node.elements.length;
      if (!node.elements.length || node.elements.length > 64 || items > 1024)
        reject(node, "list size outside Blasto limits");
      return "[" + node.elements.map(emit).join(", ") + "]";
    }
    reject(node, "unsupported expression");
  }

  function bind(node, scope, mutable) {
    const n = name(node);
    if (scope.has(n) || functions.has(n)) reject(node, "duplicate or shadowed name");
    scope.set(n, mutable);
    return n;
  }
  function block(nodes, scope, main, depth) {
    if (depth > 32) reject(nodes[0] ?? file, "too many nested blocks");
    const pad = "    ".repeat(depth + 1);
    const lines = [];
    function branch(body) {
      if (ts.isVariableStatement(body)) reject(body, "declarations need braces");
      const statements = ts.isBlock(body) ? body.statements : [body];
      return block(statements, new Map(scope), main, depth + 1);
    }
    for (const s of nodes) {
      if (ts.isVariableStatement(s)) {
        const list = s.declarationList;
        const kind = list.flags & ts.NodeFlags.BlockScoped;
        const mutable = kind === ts.NodeFlags.Let;
        const d = list.declarations[0];
        if (s.modifiers || (!mutable && kind !== ts.NodeFlags.Const)
            || list.declarations.length !== 1 || list.declarations.hasTrailingComma
            || d.type || d.exclamationToken || !d.initializer) reject(s, "expected const or let with a value");
        const value = expr(d.initializer, scope);
        const n = bind(d.name, scope, mutable);
        lines.push("let " + (mutable ? "mut " : "") + n + " = " + value + ";");
      } else if (ts.isIfStatement(s)) {
        let line = "if " + expr(s.expression, scope) + " " + branch(s.thenStatement);
        if (s.elseStatement) line += " else " + branch(s.elseStatement);
        lines.push(line);
      } else if (ts.isExpressionStatement(s)) {
        const e = s.expression;
        if (main && ts.isCallExpression(e)) lines.push(call(e, scope, true) + ";");
        else if (ts.isBinaryExpression(e) && e.operatorToken.kind === K.EqualsToken) {
          const n = name(e.left);
          if (!scope.get(n)) reject(e.left, "only let bindings can be assigned");
          lines.push(n + " = " + expr(e.right, scope) + ";");
        } else reject(s);
      } else if (!main && depth === 0 && s === nodes.at(-1) && ts.isReturnStatement(s) && s.expression) {
        lines.push(expr(s.expression, scope));
      } else reject(s, "unsupported statement");
    }
    return "{\n" + lines.map(line => pad + line + "\n").join("") + "    ".repeat(depth) + "}";
  }

  const output = [];
  for (const [id, fn] of functions) {
    const scope = new Map();
    const params = fn.parameters.map(p => {
      if (p.modifiers || p.dotDotDotToken || p.questionToken || p.initializer || !p.type)
        reject(p, "expected a required typed parameter");
      return bind(p.name, scope, false) + ": " + type(p.type);
    });
    const main = id === "main";
    const body = fn.body.statements;
    if (!main && (!body.length || !ts.isReturnStatement(body.at(-1))))
      reject(fn.body, "helper must end with return");
    const result = main ? "" : " -> " + type(fn.type);
    output.push("fn " + id + "(" + params.join(", ") + ")" + result + " " + block(body, scope, main, 0));
  }
  if (!prints) reject(0, "main must print");
  return output.join("\n\n") + "\n";
}

module.exports = lower;
if (require.main === module) {
  try {
    const input = require("node:fs").readFileSync(0);
    process.stdout.write(lower(new TextDecoder("utf-8", { fatal: true }).decode(input)));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
