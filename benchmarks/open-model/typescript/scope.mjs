import { readFileSync } from 'node:fs'
import { repair } from './repair.mjs'
const answers = JSON.parse(readFileSync(0, 'utf8'))
console.log(JSON.stringify(answers.map(([reply, starter]) => repair(reply, starter))))
