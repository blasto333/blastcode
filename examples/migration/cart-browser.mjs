// Run the same checks in a browser and in Node. Only the calculation belongs on the page.
export function checkCart(cart, cases) {
  if (typeof cart.total !== 'function' || 'checkout' in cart || 'main' in cart ||
      Reflect.ownKeys(cart).length !== 1) {
    throw new Error('Expected the browser to expose only total')
  }

  // An i64 needs a BigInt. Reject a rounded Number before checking the good orders.
  try {
    cart.total(Number.MAX_SAFE_INTEGER + 1, 1n)
    throw new Error('The cart accepted an unsafe Number')
  } catch (error) {
    if (!(error instanceof TypeError)) throw error
  }

  const large = 9007199254740993n
  if (cart.total(large, 1n) !== large) throw new Error('Lost precision in an i64 total')

  return cases.map(([price, quantity]) => {
    const total = cart.total(BigInt(price), BigInt(quantity))
    if (typeof total !== 'bigint') throw new Error('Expected an i64 total as a BigInt')
    return total.toString()
  })
}

if (typeof process !== 'undefined' && process.versions?.node && process.argv[1]) {
  const { pathToFileURL } = await import('node:url')
  if (import.meta.url === pathToFileURL(process.argv[1]).href) {
    const { readFileSync } = await import('node:fs')
    const { join } = await import('node:path')
    const bundle = process.argv[2]
    const { Blasto } = await import(pathToFileURL(join(bundle, 'blasto.mjs')).href)
    const cart = await Blasto.load(new WebAssembly.Module(readFileSync(join(bundle, 'program.wasm'))))
    const cases = JSON.parse(readFileSync(0, 'utf8'))
    console.log(JSON.stringify(checkCart(cart, cases)))
  }
}
