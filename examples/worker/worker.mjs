// Wrangler bundles the static .wasm imports as precompiled WebAssembly modules.
import modules from './build/modules.mjs'
import { handle } from './adapter.mjs'

export default {
  fetch(request) {
    return handle(request, modules)
  },
}
