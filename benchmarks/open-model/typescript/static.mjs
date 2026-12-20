// TypeScript control. Only static diagnostics and the requested main signature
// count here. A successful check says nothing about a program's output.
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import ts from 'typescript'

if (ts.version !== '5.9.3') throw Error('Run npm ci in the experiment directory')
const K = ts.SyntaxKind
const options = {
  target: ts.ScriptTarget.ES2022, strict: true, noEmit: true,
  noResolve: true, noLib: true, types: [], skipLibCheck: true
}

// Read only trusted declarations, before accepting any answers. Reuse their
// syntax trees but give each answer its own Program and type checker.
const libDir = dirname(ts.getDefaultLibFilePath(options))
const libs = new Map()
function loadLibrary(name) {
  const file = `lib.${name}.d.ts`
  if (libs.has(file)) return
  const text = readFileSync(join(libDir, file), 'utf8')
  const tree = ts.createSourceFile(file, text, options.target, true)
  libs.set(file, tree)
  for (const ref of tree.libReferenceDirectives) loadLibrary(ref.fileName)
}
loadLibrary('es2022')
loadLibrary('dom')

function diagnostics(file) {
  // Never delegate to a disk-backed compiler host, even for failed lookups.
  const files = new Map(libs).set(file.fileName, file)
  const host = {
    getSourceFile: name => files.get(name),
    readFile: name => files.get(name)?.text,
    fileExists: name => files.has(name),
    getDefaultLibFileName: () => 'lib.es2022.d.ts',
    getCanonicalFileName: name => name,
    getCurrentDirectory: () => '/',
    useCaseSensitiveFileNames: () => true,
    getNewLine: () => '\n',
    writeFile() { throw Error('Emission disabled') }
  }
  const program = ts.createProgram([...files.keys()], options, host)
  const error = program.getSyntacticDiagnostics(file)[0] ?? program.getSemanticDiagnostics(file)[0]
  if (error) {
    const { line, character } = file.getLineAndCharacterOfPosition(error.start ?? 0)
    return `${line + 1}:${character + 1} TS${error.code} ` +
      ts.flattenDiagnosticMessageText(error.messageText, ' ').slice(0, 300)
  }
}

function usesModules(node) {
  return node.kind === K.ImportKeyword || ts.isImportTypeNode(node) ||
    ts.isImportEqualsDeclaration(node) || ts.isModuleDeclaration(node) ||
    ts.forEachChild(node, usesModules)
}

function signature(file, params) {
  const mains = file.statements.filter(s => ts.isFunctionDeclaration(s) && s.name?.text === 'main')
  const main = mains[0]
  if (mains.length !== 1 || !main.body || main.parameters.length !== params.length)
    return { names: false, types: false }
  const names = main.parameters.every((p, i) => ts.isIdentifier(p.name) && p.name.text === params[i][0])
  const primitive = { number: K.NumberKeyword, string: K.StringKeyword, boolean: K.BooleanKeyword }
  const types = main.type?.kind === K.VoidKeyword && !main.typeParameters && !main.asteriskToken &&
    main.parameters.every((p, i) => !p.questionToken && !p.initializer && !p.dotDotDotToken &&
      p.type && p.type.kind === primitive[params[i][1]])
  return { names, types }
}

export function check({ source, params }) {
  const file = ts.createSourceFile('answer.ts', source, options.target, true)
  const { names, types } = signature(file, params)
  let detail
  // Inspect parser metadata so a string containing "@ts-ignore" stays legal.
  if (file.pragmas.size || file.commentDirectives?.length)
    detail = 'Compiler directives are disallowed'
  else if (ts.isExternalModule(file) || usesModules(file))
    detail = 'Modules are disallowed'
  else
    detail = diagnostics(file)
  const checked = !detail
  const correct = checked && types && names
  if (checked && !correct) detail = 'Expected one implementation of the requested main signature'
  return { checked, types, names, correct, detail }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const answers = JSON.parse(readFileSync(0, 'utf8'))
  console.log(JSON.stringify(answers.map(check)))
}
