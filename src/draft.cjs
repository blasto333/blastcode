// Embedded by blasto fix. Interactive drafts use only Git before confirmation.
// Auto PR also checks GitHub ownership and duplicates before requesting a fix.
// No shell, patch application, local Git writes or arbitrary GitHub endpoints.
const { spawnSync } = require('node:child_process')
const { createHash, randomBytes } = require('node:crypto')
const { lstatSync, readFileSync } = require('node:fs')
const [file, revision, confirmed, automatic] = process.argv.slice(1)

class Refusal extends Error {}
function check(ok, reason) {
  if (!ok) throw new Refusal(reason)
}

function command(tool, args, input) {
  const result = spawnSync(tool, args, {
    input, timeout: 30000, maxBuffer: 2 * 1024 * 1024, windowsHide: true,
    env: {
      ...process.env, GIT_ALLOW_PROTOCOL: '', GIT_NO_REPLACE_OBJECTS: '1',
      GIT_OPTIONAL_LOCKS: '0', GH_PROMPT_DISABLED: '1', GH_NO_UPDATE_NOTIFIER: '1'
    }
  })
  check(result.status === 0 && !result.error, tool === 'git'
    ? 'Check Git, the tracked file and the origin in your repository root.'
    : 'GitHub request failed. Check gh auth status and repository permissions before retrying.')
  return result.stdout
}

function git(...args) {
  return command('git', ['-c', 'core.fsmonitor=false', ...args]).toString().replace(/\r?\n$/, '')
}

function checkout() {
  check(git('rev-parse', '--show-prefix') === '' && git('symbolic-ref', 'HEAD') === 'refs/heads/main',
    'Run at the root of your trusted main checkout.')
  const origin = git('config', '--local', '--get-all', 'remote.origin.url')
  const match = /^(?:https:\/\/github\.com\/|git@github\.com:)([a-zA-Z0-9-]+\/[a-zA-Z0-9_][a-zA-Z0-9_.-]*?)(?:\.git)?$/.exec(origin)
  check(match && git('remote', 'get-url', '--all', 'origin') === origin &&
    git('remote', 'get-url', '--push', '--all', 'origin') === origin,
    'Use one github.com HTTPS or SSH origin without credentials or rewrites.')
  const repo = match[1]
  check(repo.toLowerCase() !== 'blasto333/blasto' || file !== 'examples/cart.blasto',
    'The intentional Blasto demo stays broken. Use a preview instead.')
  const base = git('rev-parse', 'HEAD')
  const blob = git('rev-parse', base + ':' + file)
  check(/^[0-9a-f]{40}$/.test(base) && /^[0-9a-f]{40}$/.test(blob) &&
    git('ls-tree', base, '--', file) === `100644 blob ${blob}\t${file}` &&
    git('ls-files', '--stage', '--', file) === `100644 ${blob} 0\t${file}`,
  'Use a committed regular file without staged edits.')
  const original = command('git', ['cat-file', 'blob', blob])
  check(lstatSync(file).isFile() && readFileSync(file).equals(original) &&
    createHash('sha256').update(original).digest('hex') === revision,
  'The file must match the exact tested revision and HEAD.')
  return { repo, base, blob, target: repo + '@' + base }
}

function api(endpoint, body) {
  const args = ['api', '--hostname', 'github.com', endpoint]
  if (body) args.push('--method', 'POST', '--input', '-')
  return JSON.parse(command('gh', args, JSON.stringify(body)))
}

function objectId(object) {
  check(/^[0-9a-f]{40}$/.test(object.sha), 'Missing GitHub object ID.')
  return object.sha
}

function submit({ repo, base, blob, target }, content) {
  check(!automatic || automatic === repo, 'Auto PR requires the exact origin OWNER/REPO.')
  check(!confirmed || confirmed.split('#')[0] === target, 'The checkout changed during review.')
  const request = (path, body) => api(`repos/${repo}/${path}`, body)
  const owner = api('user')
  const project = api('repos/' + repo)
  check(Number.isSafeInteger(owner.id) && owner.id === project.owner.id &&
    project.owner.type === 'User' && project.full_name.toLowerCase() === repo.toLowerCase() &&
    project.default_branch === 'main' && !project.archived && !project.disabled,
  'Sign in as the personal repository owner and check that main is the default branch.')
  function current() {
    check(request('git/ref/heads/main').object.sha === base,
      'GitHub main changed. Update your checkout and verify again.')
  }
  current()
  const original = request(`contents/${file}?ref=${base}`)
  check(original.type === 'file' && original.sha === blob && original.encoding === 'base64' &&
    createHash('sha256').update(Buffer.from(original.content, 'base64')).digest('hex') === revision,
  'The committed GitHub file does not match the verified source.')

  const branch = 'blasto-repair/' + (automatic ? base : randomBytes(12).toString('hex'))
  if (automatic) {
    check(Number.isSafeInteger(project.id), 'Missing GitHub repository ID.')
    const head = encodeURIComponent(project.owner.login + ':' + branch)
    const prior = request('pulls?state=all&per_page=1&head=' + head)
    const refs = request('git/matching-refs/heads/' + branch)
    check(Array.isArray(prior) && prior.length === 0 && Array.isArray(refs) && refs.length === 0,
      'Auto PR already has a branch or PR for this main revision.')
    const identity = target + '#' + project.id
    if (!confirmed) return identity
    check(confirmed === identity, 'The repository changed during review.')
  }
  check(confirmed && content.length, 'Missing authorization or proposed source.')
  const title = 'Repair ' + file
  const tree = request('git/trees', {
    base_tree: objectId(request('git/commits/' + base).tree),
    tree: [{ path: file, type: 'blob', mode: '100644', content }]
  })
  const commit = objectId(request('git/commits', { message: title, parents: [base], tree: objectId(tree) }))
  current()
  check(checkout().target === target, 'The checkout changed. No branch was requested.')
  const url = 'https://github.com/' + repo
  try {
    request('git/refs', { ref: 'refs/heads/' + branch, sha: commit })
    current()
    check(request('git/ref/heads/' + branch).object.sha === commit, 'Review branch moved.')
    const pr = request('pulls', {
      title, head: branch, base: 'main', draft: true,
      body: 'Blasto checked one calculation on native and WASI, including separate examples. ' +
        'Review the diff, sensitive behavior and required checks before merging.'
    })
    check(pr.draft === true && pr.head.sha === commit && pr.base.sha === base &&
      Number.isSafeInteger(pr.number), 'Check the draft head and base.')
    return url + '/pull/' + pr.number
  } catch {
    throw new Refusal('Could not confirm a draft. Inspect the branch and check for an existing PR: ' +
      url + '/compare/main...' + branch)
  }
}

try {
  const local = checkout()
  process.stdout.write(confirmed || automatic ? submit(local, readFileSync(0, 'utf8')) : local.target)
} catch (error) {
  process.stderr.write(error instanceof Refusal ? error.message : 'Cannot verify the checkout or GitHub response.')
  process.exitCode = 2
}
