const WIDTH = 600
const MIDDLE = 27

function centers(count: number): number[] {
  return Array.from(
    { length: count },
    (_, place) => (WIDTH * (place + 0.5)) / count,
  )
}

export function structureLines(above: number, below: number): string {
  const starts = centers(above)
  const ends = centers(below)
  const all = [...starts, ...ends]
  const left = Math.min(...all)
  const right = Math.max(...all)
  const bend = (right - left) / 3
  const path = [
    ...starts.map((x) => `M${x} 0 L${x + 1} ${MIDDLE}`),
    `M${left} ${MIDDLE} C${left + bend} 30 ${right - bend} 24 ${right} ${MIDDLE}`,
    ...ends.map((x) => `M${x} ${MIDDLE} L${x - 1} 56`),
  ].join(' ')
  const drawing = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDTH} 54" preserveAspectRatio="none" stroke-linecap="round" stroke-linejoin="round"><path d="${path}" fill="none" stroke="#1E3D76" stroke-width="3.6" vector-effect="non-scaling-stroke"/></svg>`
  return `url("data:image/svg+xml,${encodeURIComponent(drawing)}")`
}
