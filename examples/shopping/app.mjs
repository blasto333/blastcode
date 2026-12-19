// The build bundles the Blasto loader and the compiled program with this file.
const form = document.querySelector('#add')
const input = document.querySelector('#item')
const list = document.querySelector('#items')
const message = document.querySelector('#status')
const remaining = document.querySelector('#remaining')
const empty = document.querySelector('#empty')
const undo = document.querySelector('#undo')
const storage = document.querySelector('#storage')

const key = 'blasto.shopping.v1'
const limit = 100
let snapshot
let items = []
let removed

function valid(item) {
  return item !== null && typeof item === 'object' && Object.keys(item).length === 2 &&
    typeof item.bought === 'boolean' && typeof item.name === 'string' &&
    item.name.length <= 80 && item.name.trim() !== '' && !/[\0\uD800-\uDFFF]/u.test(item.name)
}

// Keep the original data intact if it is unreadable or another tab changed it.
function readList(makeItem) {
  let raw
  try {
    raw = localStorage.getItem(key)
  } catch {
    storage.textContent = 'Changes last until you close this page.'
  }
  if (raw == null) {
    snapshot = raw
    return ['Bread', 'Apples', 'Milk'].map(name => makeItem(name, false))
  }
  try {
    const saved = raw.length <= 65536 && JSON.parse(raw)
    if (Array.isArray(saved) && saved.length <= limit && saved.every(valid)) {
      snapshot = raw
      storage.textContent = 'Saved in this browser.'
      return saved
    }
  } catch {
    // Leave unrecognized data alone.
  }
  storage.textContent = 'Saved list could not be read. Changes stay on this page.'
  return []
}

function save() {
  if (snapshot === undefined) return
  try {
    if (localStorage.getItem(key) !== snapshot) {
      snapshot = undefined
      storage.textContent = 'Your saved list changed elsewhere. Changes stay on this page.'
      return
    }
    const next = JSON.stringify(items)
    localStorage.setItem(key, next)
    snapshot = next
    storage.textContent = 'Saved in this browser.'
  } catch {
    snapshot = undefined
    storage.textContent = 'Changes last until you close this page.'
  }
}

function update(text) {
  const left = items.filter(item => !item.bought).length
  remaining.textContent = !items.length ? '0 items' : left ? left + ' left to buy' : 'All done!'
  empty.hidden = items.length > 0
  undo.hidden = !removed
  undo.disabled = items.length >= limit
  message.textContent = text
  if (text || snapshot === null) save()
}

async function start() {
  const bytes = Uint8Array.from(atob(wasmBase64), c => c.charCodeAt(0))
  const shop = await Blasto.load(new WebAssembly.Module(bytes))

  function makeItem(name, bought) {
    const item = JSON.parse(shop.item(name, bought))
    if (!valid(item) || item.bought !== bought) throw new Error('Invalid item')
    return item
  }

  function row(item) {
    const li = document.createElement('li')
    const label = document.createElement('label')
    const check = document.createElement('input')
    check.type = 'checkbox'
    check.checked = item.bought
    const name = document.createElement('span')
    name.textContent = item.name
    label.append(check, name)

    const remove = document.createElement('button')
    remove.type = 'button'
    remove.className = 'remove'
    remove.title = 'Remove ' + item.name
    remove.setAttribute('aria-label', remove.title)
    remove.textContent = '×'
    li.append(label, remove)

    check.addEventListener('change', () => {
      try {
        item.bought = makeItem(item.name, check.checked).bought
      } catch {
        check.checked = item.bought
        message.textContent = 'Could not update this item.'
        return
      }
      update(item.name + (item.bought ? ' checked off.' : ' back on the list.'))
    })
    remove.addEventListener('click', () => {
      const index = items.indexOf(item)
      removed = { index, item }
      items.splice(index, 1)
      const neighbor = li.nextElementSibling || li.previousElementSibling
      li.remove()
      update('Removed ' + item.name + '.')
      const focusTarget = neighbor?.querySelector('button') || input
      focusTarget.focus()
    })
    return li
  }

  items = readList(makeItem)
  list.replaceChildren(...items.map(row))
  update('')
  input.disabled = false
  form.querySelector('button').disabled = false

  form.addEventListener('submit', event => {
    event.preventDefault()
    input.focus()
    if (items.length >= limit) {
      message.textContent = 'List full. Remove an item to add another.'
      return
    }
    if (!input.value.trim()) {
      message.textContent = 'Enter an item name.'
      return
    }
    if (input.value.length > 80) {
      message.textContent = 'Use 80 characters or fewer.'
      return
    }
    let item
    try {
      item = makeItem(input.value, false)
    } catch {
      message.textContent = 'Could not add this item. Try another name.'
      return
    }
    items.push(item)
    list.append(row(item))
    input.value = ''
    update('Added ' + item.name + '.')
  })

  undo.addEventListener('click', () => {
    if (!removed || items.length >= limit) return
    const { index, item } = removed
    const li = row(item)
    items.splice(index, 0, item)
    list.insertBefore(li, list.children[index] || null)
    removed = undefined
    update('Restored ' + item.name + '.')
    li.querySelector('input').focus()
  })
}

start().catch(() => {
  message.textContent = 'Could not start the shopping list. Reload the page to try again.'
})
