const waiting = new Set<() => void>()
let laidOut: ResizeObserver | undefined

function waitForLayout() {
  requestAnimationFrame(() => laidOut?.observe(document.documentElement))
}

function takeTurn() {
  laidOut?.disconnect()
  const [draw] = waiting
  if (draw) {
    waiting.delete(draw)
    draw()
  }
  if (waiting.size > 0) waitForLayout()
  else laidOut = undefined
}

export function askTurn(draw: () => void) {
  waiting.add(draw)
  if (laidOut) return
  laidOut = new ResizeObserver(takeTurn)
  waitForLayout()
}

export function leaveTurn(draw: () => void) {
  waiting.delete(draw)
}
