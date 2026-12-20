const status = document.querySelector('#status')
const count = document.querySelector('#count')
const admit = document.querySelector('#check-in')
const undo = document.querySelector('#undo')
const seats = [...document.querySelectorAll('ol li')]

function unavailable() {
  admit.disabled = undo.disabled = true
  status.textContent = 'Check-in unavailable'
  count.textContent = 'Refresh to try again'
}

// The two builds supply the same calculation from a file or from embedded bytes.
export async function start(loadRoom) {
  let room
  try {
    room = await loadRoom()
  } catch {
    unavailable()
    return
  }
  let guests = 0
  function update(next) {
    try {
      const left = room.remaining(next)
      guests = next
      seats.forEach((seat, i) => seat.classList.toggle('taken', i < guests))
      count.textContent = guests + ' of ' + seats.length + ' checked in'
      status.textContent = left === 0 ? 'Class full' : left + (left === 1 ? ' seat left' : ' seats left')
      const focused = document.activeElement
      admit.disabled = left === 0
      undo.disabled = guests === 0
      if (focused === admit && admit.disabled) undo.focus()
      if (focused === undo && undo.disabled) admit.focus()
    } catch {
      unavailable()
    }
  }
  admit.addEventListener('click', () => update(guests + 1))
  undo.addEventListener('click', () => update(guests - 1))
  update(0)
}
