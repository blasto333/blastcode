// Validate the full-function response without ever emitting or executing it.
// Both arms use this same syntax-only scope gate before their own type checker.
import ts from 'typescript'

const K = ts.SyntaxKind
const calls = new Set(['trim', 'toUpperCase', 'toLowerCase', 'startsWith', 'endsWith', 'includes'])
const binary = new Set([K.PlusToken, K.MinusToken, K.AsteriskToken, K.SlashToken,
  K.PercentToken, K.EqualsEqualsEqualsToken, K.ExclamationEqualsEqualsToken,
  K.GreaterThanToken, K.LessThanToken, K.GreaterThanEqualsToken, K.LessThanEqualsToken,
  K.AmpersandAmpersandToken, K.BarBarToken])

function allowed(node, inputs) {
  if (ts.isIdentifier(node)) return inputs.has(node.text)
  if (ts.isNumericLiteral(node) || ts.isStringLiteral(node) ||
      node.kind === K.TrueKeyword || node.kind === K.FalseKeyword) return true
  if (ts.isParenthesizedExpression(node)) return allowed(node.expression, inputs)
  if (ts.isPrefixUnaryExpression(node)) return [K.MinusToken, K.ExclamationToken].includes(node.operator) &&
      allowed(node.operand, inputs)
  if (ts.isBinaryExpression(node)) return binary.has(node.operatorToken.kind) &&
      allowed(node.left, inputs) && allowed(node.right, inputs)
  if (ts.isConditionalExpression(node)) return [node.condition, node.whenTrue, node.whenFalse]
    .every(n => allowed(n, inputs))
  if (ts.isCallExpression(node)) {
    const callee = node.expression
    return !node.questionDotToken && !node.typeArguments &&
      ts.isPropertyAccessExpression(callee) && !callee.questionDotToken &&
      calls.has(callee.name.text) && allowed(callee.expression, inputs) &&
      node.arguments.every(n => allowed(n, inputs))
  }
  return false
}

// Comments and whitespace alone cannot turn the starter into a repair.
// Tokenize so that spaces inside a quoted value remain significant.
function tokens(text) {
  const scanner = ts.createScanner(ts.ScriptTarget.ES2022, true, ts.LanguageVariant.Standard, text)
  const result = []
  while (scanner.scan() !== K.EndOfFileToken) result.push(scanner.getTokenText())
  return JSON.stringify(result)
}

export function repair(source, starter) {
  const file = ts.createSourceFile('answer.ts', source, ts.ScriptTarget.ES2022, true)
  if (file.parseDiagnostics.length || file.statements.length !== 1) return null
  const fn = file.statements[0]
  if (!ts.isFunctionDeclaration(fn) || fn.body?.statements.length !== 1) return null
  const statement = fn.body.statements[0]
  if (!ts.isExpressionStatement(statement)) return null
  const call = statement.expression
  if (!ts.isCallExpression(call) || call.arguments.length !== 1) return null
  const arg = call.arguments[0]
  // Preserve every byte outside the expression except ordinary formatting.
  const prefix = 'console.log('
  const cut = starter.indexOf(prefix) + prefix.length
  const compact = text => text.replace(/\s+/g, '').replace(/;}/g, '}')
  if (compact(source.slice(0, arg.getStart())) !== compact(starter.slice(0, cut)) ||
      compact(source.slice(arg.end)) !== compact(starter.slice(starter.lastIndexOf(');')))) return null
  if (!allowed(arg, new Set(fn.parameters.map(p => p.name.getText())))) return null
  const end = starter.lastIndexOf(');')
  if (tokens(arg.getText()) === tokens(starter.slice(cut, end))) return null
  return starter.slice(0, cut) + arg.getText() + starter.slice(end)
}
