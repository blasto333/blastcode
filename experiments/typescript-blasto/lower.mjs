// Parse only. Never ask TypeScript to resolve modules, emit code or run a program.
import ts from 'typescript'

const K = ts.SyntaxKind
const integers = /^[ui](8|16|32|64)$/
const operators = new Map(['+', '-', '*', '/', '%', '<', '<=', '>', '>=', '&&', '||']
  .map(op => [op, op]))
operators.set('===', '==')
operators.set('!==', '!=')
const methods = new Map(Object.entries({
  trim: 'trim', toUpperCase: 'upper', toLowerCase: 'lower', includes: 'contains',
  startsWith: 'starts_with', endsWith: 'ends_with', replaceAll: 'replace', repeat: 'repeat'
}))
const library = new Set([...methods.values(), 'join', 'bytes', 'chars', 'slice', 'strip_prefix', 'strip_suffix'])

export function lower(source, fileName, api = 'familiar') {
  if (!['syntax', 'familiar'].includes(api)) throw Error('Expected syntax or familiar')
  const familiar = api === 'familiar'
  const file = ts.createSourceFile(fileName, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS)
  const lines = [], locations = []
  const helpers = new Set()
  let locals = new Map()
  let depth = 0

  function location(pos) {
    const { line, character } = file.getLineAndCharacterOfPosition(pos)
    return `${fileName}:${line + 1}:${character + 1}`
  }

  function fail(node, message = 'Unsupported syntax') {
    throw Error(`${location(node.getStart(file))}: ${message} (${ts.SyntaxKind[node.kind]})`)
  }

  // Each Blasto statement gets its own line, even in a one-line TS program.
  function emit(node, line) {
    locations.push(location(node.getStart(file)))
    lines.push('    '.repeat(depth) + line)
  }

  function name(node) {
    if (ts.isIdentifier(node) && ['this', 'undefined'].includes(node.text))
      fail(node, `Unsupported identifier '${node.text}'`)
    if (!ts.isIdentifier(node) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(node.getText(file)) ||
        node.text.startsWith('__ts')) {
      fail(node, 'Expected a simple identifier without the reserved __ts prefix')
    }
    return node.text
  }

  function declare(node, mutable) {
    const id = name(node)
    if (locals.has(id) || helpers.has(id) || ['console', 'text', 'print', 'len'].includes(id))
      fail(node, `Duplicate or reserved name '${id}'`)
    locals.set(id, mutable)
    return id
  }

  function variable(node, write = false) {
    const id = name(node)
    if (!locals.has(id)) fail(node, `Unknown variable '${id}'`)
    if (write && !locals.get(id)) fail(node, `Cannot assign to read-only '${id}'`)
    return id
  }

  function type(node, arrays = false) {
    if (node.kind === K.StringKeyword) return 'str'
    if (node.kind === K.BooleanKeyword) return 'bool'
    if (arrays && ts.isArrayTypeNode(node)) return '[' + type(node.elementType) + ']'
    if (integers.test(node.getText(file))) return node.getText(file)
    fail(node, 'Use string, boolean or a precise integer type such as u32')
  }

  function call(node, statement = false) {
    const fn = node.expression
    if (node.questionDotToken || fn.questionDotToken || node.typeArguments)
      fail(node, 'Optional and generic calls are unsupported')
    const args = node.arguments.map(expr)
    if (statement) {
      const log = familiar
        ? ts.isPropertyAccessExpression(fn) && fn.expression.getText(file) === 'console' && name(fn.name) === 'log'
        : ts.isIdentifier(fn) && name(fn) === 'print'
      if (!log) fail(node, familiar ? 'Expected console.log(...)' : 'Expected print(...)')
      return `print(${args.join(', ')})`
    }
    if (ts.isIdentifier(fn)) {
      const id = name(fn)
      if (helpers.has(id) && id !== 'main' || !familiar && id === 'len')
        return `${id}(${args.join(', ')})`
    }
    if (ts.isPropertyAccessExpression(fn)) {
      const id = name(fn.name)
      if (familiar && methods.has(id))
        return `text.${methods.get(id)}(${[expr(fn.expression), ...args].join(', ')})`
      if (!familiar && fn.expression.getText(file) === 'text' && library.has(id))
        return `text.${id}(${args.join(', ')})`
    }
    fail(node, `Unsupported call in ${api} mode`)
  }

  function expr(node) {
    if (ts.isIdentifier(node)) return variable(node)
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) {
      if (/[\x00-\x08\x0b\x0c\x0e-\x1f]|[\ud800-\udfff]/u.test(node.text))
        fail(node, 'Unsupported control character or unpaired surrogate')
      return JSON.stringify(node.text)
    }
    if (ts.isNumericLiteral(node)) {
      if (!/^(0|[1-9][0-9]*)$/.test(node.getText(file))) fail(node, 'Use decimal integers only')
      return node.getText(file) // Never round through a JS Number.
    }
    if ([K.TrueKeyword, K.FalseKeyword].includes(node.kind)) return node.getText(file)
    if (ts.isParenthesizedExpression(node)) return '(' + expr(node.expression) + ')'
    if (ts.isCallExpression(node)) return call(node)
    if (ts.isPrefixUnaryExpression(node) && [K.MinusToken, K.ExclamationToken].includes(node.operator))
      return ts.tokenToString(node.operator) + expr(node.operand)
    if (ts.isConditionalExpression(node))
      return `(if ${expr(node.condition)} { ${expr(node.whenTrue)} } else { ${expr(node.whenFalse)} })`
    if (ts.isArrayLiteralExpression(node)) {
      if (!node.elements.length) fail(node, 'Give an empty array a local type such as u32[]')
      return '[' + node.elements.map(expr).join(', ') + ']'
    }
    if (ts.isPropertyAccessExpression(node) && familiar && !node.questionDotToken && name(node.name) === 'length')
      return `len(${expr(node.expression)})`
    if (ts.isElementAccessExpression(node)) fail(node, 'Handle a missing item with items[i] ?? fallback')
    if (ts.isBinaryExpression(node)) {
      const { left, right, operatorToken } = node
      if (operatorToken.kind === K.QuestionQuestionToken && ts.isElementAccessExpression(left) && !left.questionDotToken) {
        if (ts.isBinaryExpression(right) && [K.BarBarToken, K.AmpersandAmpersandToken].includes(right.operatorToken.kind))
          fail(right, 'Parenthesize logical operators when mixing them with ??')
        const read = `${variable(left.expression)}[${expr(left.argumentExpression)}]`
        return `(if let __tsItem = ${read} { __tsItem } else { ${expr(right)} })`
      }
      if ([K.BarBarToken, K.AmpersandAmpersandToken].includes(operatorToken.kind) &&
          [left, right].some(n => ts.isBinaryExpression(n) && n.operatorToken.kind === K.QuestionQuestionToken))
        fail(node, 'Parenthesize logical operators when mixing them with ??')
      const op = operators.get(operatorToken.getText(file))
      if (!op) fail(operatorToken, 'Unsupported operator (use === or !== for equality)')
      return `(${expr(left)} ${op} ${expr(right)})`
    }
    fail(node)
  }

  function binding(list) {
    if (!ts.isVariableDeclarationList(list) || !(list.flags & (ts.NodeFlags.Let | ts.NodeFlags.Const)) ||
        list.flags & ts.NodeFlags.Using || list.declarations.length !== 1) fail(list, 'Use one const or let')
    const d = list.declarations[0]
    if (d.exclamationToken) fail(d)
    return d
  }

  function local(list) {
    const d = binding(list)
    if (!d.initializer) fail(d, 'An initializer is required')
    const mutable = Boolean(list.flags & ts.NodeFlags.Let)
    if (d.type && ts.isArrayTypeNode(d.type)) {
      if (!ts.isArrayLiteralExpression(d.initializer)) fail(d, 'Initialize a typed array with a literal')
      const items = d.initializer.elements.map(expr)
      const id = declare(d.name, false)
      emit(list, `let mut ${id}: ${type(d.type, true)} = [];`)
      items.forEach((value, i) => emit(d.initializer.elements[i], `${id}.push(${value});`))
      return
    }
    const value = expr(d.initializer)
    const id = declare(d.name, mutable)
    const annotation = d.type ? ': ' + type(d.type) : ''
    emit(list, `let ${mutable ? 'mut ' : ''}${id}${annotation} = ${value};`)
  }

  function update(node) {
    if ((ts.isPostfixUnaryExpression(node) || ts.isPrefixUnaryExpression(node)) &&
        [K.PlusPlusToken, K.MinusMinusToken].includes(node.operator)) {
      const id = variable(node.operand, true)
      return `${id} = ${id} ${node.operator === K.PlusPlusToken ? '+' : '-'} 1;`
    }
    if (ts.isBinaryExpression(node)) {
      const id = variable(node.left, true)
      const op = node.operatorToken.getText(file)
      if (op === '=') return `${id} = ${expr(node.right)};`
      if (/^[+*%/-]=$/.test(op)) return `${id} = ${id} ${op[0]} ${expr(node.right)};`
    }
    fail(node, 'Expected an assignment or increment')
  }

  function block(node, loop, increment) {
    const outer = locals
    locals = new Map(outer)
    depth++
    if (ts.isBlock(node)) node.statements.forEach(s => statement(s, loop))
    else if (ts.isVariableStatement(node)) fail(node, 'Use braces around a declaration')
    else statement(node, loop)
    locals = outer
    if (increment) emit(increment, update(increment))
    depth--
    emit(node, '}')
  }

  function statement(node, loop) {
    if (ts.isVariableStatement(node) && !node.modifiers) return local(node.declarationList)
    if (ts.isExpressionStatement(node)) {
      const e = node.expression
      return emit(node, ts.isCallExpression(e) ? call(e, true) + ';' : update(e))
    }
    if (ts.isIfStatement(node)) {
      emit(node, `if ${expr(node.expression)} {`)
      block(node.thenStatement, loop)
      if (node.elseStatement) {
        emit(node.elseStatement, 'else {')
        block(node.elseStatement, loop)
      }
      return
    }
    if (ts.isWhileStatement(node)) {
      emit(node, `while ${expr(node.expression)} {`)
      return block(node.statement, 'while')
    }
    if (ts.isForOfStatement(node) && !node.awaitModifier) {
      const d = binding(node.initializer)
      if (d.type || d.initializer) fail(d, 'Use for (const value of values)')
      const items = expr(node.expression)
      const id = declare(d.name, false)
      emit(node, `for ${id} in ${items} {`)
      block(node.statement, 'of')
      locals.delete(id)
      return
    }
    if (ts.isForStatement(node)) {
      if (!node.initializer || !(node.initializer.flags & ts.NodeFlags.Let) ||
          !node.condition || !node.incrementor) fail(node, 'Use for (let i = 0; i < end; i++)')
      // Scope the counter and re-evaluate the condition after each increment.
      const outer = locals
      locals = new Map(outer)
      emit(node, 'if true {')
      depth++
      local(node.initializer)
      emit(node.condition, `while ${expr(node.condition)} {`)
      block(node.statement, 'counted', node.incrementor)
      depth--
      emit(node, '}')
      locals = outer
      return
    }
    if (loop && !node.label && (ts.isBreakStatement(node) || ts.isContinueStatement(node))) {
      if (ts.isContinueStatement(node) && loop === 'counted')
        fail(node, 'continue in counted loops is unsupported')
      return emit(node, ts.isBreakStatement(node) ? 'break;' : 'continue;')
    }
    fail(node, 'Unsupported statement (helpers need one final return)')
  }

  const issue = file.parseDiagnostics[0]
  if (issue) throw Error(`${location(issue.start)}: ${ts.flattenDiagnosticMessageText(issue.messageText, ' ')}`)
  for (const fn of file.statements) {
    if (!ts.isFunctionDeclaration(fn) || !fn.name || !fn.body || fn.modifiers || fn.typeParameters || fn.asteriskToken)
      fail(fn, 'Only plain function declarations are supported')
    const id = name(fn.name)
    if (helpers.has(id) || ['len', 'print', 'console', 'text'].includes(id)) fail(fn.name, 'Duplicate or reserved function')
    helpers.add(id)
  }
  if (!helpers.has('main')) fail(file, 'Expected function main(...): void')
  for (const fn of file.statements) {
    locals = new Map()
    const id = name(fn.name)
    const main = id === 'main'
    const params = fn.parameters.map(p => {
      if (!p.type || p.modifiers || p.initializer || p.dotDotDotToken || p.questionToken)
        fail(p, 'Expected a required typed parameter')
      return declare(p.name, false) + ': ' + type(p.type, !main)
    })
    if (!fn.type || main && fn.type.kind !== K.VoidKeyword) fail(fn, 'Specify a return type (void for main)')
    const result = main ? '' : ' -> ' + type(fn.type) + ' !pure'
    emit(fn, `fn ${id}(${params.join(', ')})${result} {`)
    depth++
    const body = [...fn.body.statements]
    const last = main ? null : body.pop()
    body.forEach(s => statement(s))
    if (!main) {
      if (!last || !ts.isReturnStatement(last) || !last.expression) fail(fn, 'End a helper with return value;')
      emit(last, expr(last.expression))
    }
    depth--
    emit(fn.body, '}')
  }
  return { code: lines.join('\n') + '\n', locations }
}
