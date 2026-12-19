// The position can be a valid u32 even when there is no item there.
export const menuCases = [
  ['0', 200, { item: 'Tea' }],
  ['2', 200, { item: 'No item here.' }],
  ['4294967295', 200, { item: 'No item here.' }],
  ['4294967296', 400, { error: 'invalid_request' }],
  ['-1', 400, { error: 'invalid_request' }],
  ['1', 200, { item: 'Soup' }],
]
