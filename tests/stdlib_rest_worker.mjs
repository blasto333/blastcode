// Build a Worker that calls the Phase 1 REST modules against a local server.
// Usage: node tests/stdlib_rest_worker.mjs target/release/blasto
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const cli = resolve(process.argv[2])
const cwd = mkdtempSync(join(tmpdir(), 'blasto rest worker-'))
const seen = []

const server = createServer(async (request, response) => {
  const chunks = []
  for await (const chunk of request) chunks.push(chunk)
  const body = Buffer.concat(chunks).toString()
  seen.push({ url: request.url, method: request.method, headers: request.headers, body })
  if (request.url === '/v1/customers/busy' && seen.filter(item => item.url === request.url).length < 2) {
    response.writeHead(503).end('busy')
    return
  }
  if (request.url === '/v1/customers/missing') {
    response.writeHead(401).end('no')
    return
  }
  response.writeHead(200, { 'Content-Type': 'application/json' }).end('{"ok":true}')
})

try {
  await new Promise(ready => server.listen(0, '127.0.0.1', ready))
  const { port } = server.address()
  const source = `import { getCustomer, createCustomer } from "blasto:stripe";
import { postMessage } from "blasto:slack";
import { sendSms } from "blasto:twilio";
import { sendEmail } from "blasto:resend";
import { sendGridMail } from "./sendgrid.blasto";
import { getMe } from "blasto:discord";
import { listModels } from "blasto:openai";
import { listXaiModels } from "./xai.blasto";
import { messages } from "blasto:anthropic";
import { getRepo } from "blasto:github";
import { query } from "blasto:linear";
import { getPage } from "blasto:notion";
import { listContacts } from "blasto:hubspot";
import { getRecord } from "blasto:salesforce";

@GET("/stripe", "reply") function stripeReply(): string {
  if (const reply = getCustomer("cus_tea", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/retry", "reply") function retryReply(): string {
  if (const reply = getCustomer("busy", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 2 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/missing", "reply") function missingReply(): string {
  if (const reply = getCustomer("missing", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/create", "reply") function createReply(): string {
  if (const reply = createCustomer("{\\"name\\":\\"Tea\\"}", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/slack", "reply") function slackReply(): string {
  if (const reply = postMessage("cafe", "Tea", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/twilio", "reply") function twilioReply(): string {
  if (const reply = sendSms("+15551212", "+15550000", "Tea", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", accountEnv: "CAFE_ACCOUNT", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/resend", "reply") function resendReply(): string {
  if (const reply = sendEmail("{\\"from\\":\\"cafe@example.com\\"}", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/sendgrid", "reply") function sendgridReply(): string {
  return sendGridMail("{\\"from\\":\\"cafe@example.com\\"}");
}
@GET("/discord", "reply") function discordReply(): string {
  if (const reply = getMe({ tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/openai", "reply") function openaiReply(): string {
  if (const reply = listModels({ tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/xai", "reply") function xaiReply(): string {
  return listXaiModels();
}
@GET("/anthropic", "reply") function anthropicReply(): string {
  if (const reply = messages("{\\"model\\":\\"cafe\\"}", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/github", "reply") function githubReply(): string {
  if (const reply = getRepo("cafe", "menu", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/linear", "reply") function linearReply(): string {
  if (const reply = query("{\\"query\\":\\"{ viewer { id } }\\"}", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/notion", "reply") function notionReply(): string {
  if (const reply = getPage("page1", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/hubspot", "reply") function hubspotReply(): string {
  if (const reply = listContacts({ tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
@GET("/salesforce", "reply") function salesforceReply(): string {
  if (const reply = getRecord("Account", "001", { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
function main(): void {}
`
  writeFileSync(join(cwd, 'sendgrid.blasto'), `import { sendEmail } from "blasto:sendgrid";
export function sendGridMail(mail: string): string {
  if (const reply = sendEmail(mail, { tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
`)
  writeFileSync(join(cwd, 'xai.blasto'), `import { listModels } from "blasto:xai";
export function listXaiModels(): string {
  if (const reply = listModels({ tokenEnv: "CAFE_TOKEN", baseUrlEnv: "CAFE_BASE", maxRetries: 0 })) { return reply; } else (const reason) { return "failed " + reason; }
}
`)
  writeFileSync(join(cwd, 'main.blasto'), source)
  execFileSync(cli, ['build', 'main.blasto', '--emit=worker', '--release', '-o', 'worker'], { cwd })
  const wasm = join(cwd, 'worker', 'program.wasm')
  const script = readFileSync(join(cwd, 'worker', 'worker.mjs'), 'utf8').replace(
    "import program from './program.wasm'",
    `import { readFileSync } from 'node:fs'
const program = new WebAssembly.Module(readFileSync(${JSON.stringify(wasm)}))`,
  )
  writeFileSync(join(cwd, 'local.mjs'), script)
  const worker = await import(pathToFileURL(join(cwd, 'local.mjs')))
  const env = {
    CAFE_TOKEN: 'sample-token',
    CAFE_BASE: `http://127.0.0.1:${port}`,
    CAFE_ACCOUNT: 'ACcafe',
  }
  const call = async name => {
    const response = await worker.default.fetch(new Request(`http://worker.test/${name}`), env)
    const { reply } = await response.json()
    assert.equal(response.status, 200, name)
    return reply
  }
  const last = url => seen.findLast(request => request.url === url)

  assert.equal(await call('stripe'), '{"ok":true}')
  assert.equal(last('/v1/customers/cus_tea').headers.authorization, 'Bearer sample-token')
  assert.equal(await call('create'), '{"ok":true}')
  assert.equal(last('/v1/customers').body, 'name=Tea')
  assert.equal(await call('retry'), '{"ok":true}')
  assert.equal(seen.filter(item => item.url === '/v1/customers/busy').length, 2)
  assert.equal(await call('missing'), 'failed stripe refused the key')
  assert.equal(await call('slack'), '{"ok":true}')
  assert.equal(last('/chat.postMessage').headers.authorization, 'Bearer sample-token')
  assert.equal(await call('twilio'), '{"ok":true}')
  assert.equal(last('/2010-04-01/Accounts/ACcafe/Messages.json').method, 'POST')
  assert.match(last('/2010-04-01/Accounts/ACcafe/Messages.json').headers.authorization, /^Basic /)
  assert.equal(await call('resend'), '{"ok":true}')
  assert.equal(last('/emails').method, 'POST')
  assert.equal(await call('sendgrid'), '{"ok":true}')
  assert.equal(last('/v3/mail/send').method, 'POST')
  assert.equal(await call('discord'), '{"ok":true}')
  assert.equal(last('/users/@me').headers.authorization, 'Bot sample-token')
  assert.equal(await call('openai'), '{"ok":true}')
  assert.equal(last('/v1/models').headers.authorization, 'Bearer sample-token')
  assert.equal(await call('xai'), '{"ok":true}')
  assert.equal(last('/v1/models').method, 'GET')
  assert.equal(await call('anthropic'), '{"ok":true}')
  assert.equal(last('/v1/messages').headers['x-api-key'], 'sample-token')
  assert.equal(await call('github'), '{"ok":true}')
  assert.equal(last('/repos/cafe/menu').headers.authorization, 'Bearer sample-token')
  assert.equal(await call('linear'), '{"ok":true}')
  assert.equal(last('/graphql').headers.authorization, 'sample-token')
  assert.equal(await call('notion'), '{"ok":true}')
  assert.equal(last('/v1/pages/page1').headers['notion-version'], '2022-06-28')
  assert.equal(await call('hubspot'), '{"ok":true}')
  assert.equal(last('/crm/v3/objects/contacts').method, 'GET')
  assert.equal(await call('salesforce'), '{"ok":true}')
  assert.equal(last('/services/data/v59.0/sobjects/Account/001').method, 'GET')
  console.log('Worker REST calls passed')
} finally {
  server.closeAllConnections()
  server.close()
  rmSync(cwd, { recursive: true, force: true })
}
