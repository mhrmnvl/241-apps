export type Direction = 'up' | 'right' | 'down' | 'left'

export interface Maze {
  size: number
  openings: Set<string>
}

const STEPS: Record<Direction, [number, number]> = {
  up: [0, -1],
  right: [1, 0],
  down: [0, 1],
  left: [-1, 0],
}

function neighbor(size: number, place: number, direction: Direction) {
  const [across, down] = STEPS[direction]
  const column = (place % size) + across
  const row = Math.floor(place / size) + down
  const isInside = column >= 0 && column < size && row >= 0 && row < size
  return isInside ? row * size + column : null
}

function openingKey(first: number, second: number): string {
  return `${Math.min(first, second)}-${Math.max(first, second)}`
}

export function isOpen(maze: Maze, first: number, second: number): boolean {
  return maze.openings.has(openingKey(first, second))
}

export function createMaze(
  size: number,
  random: () => number = Math.random,
): Maze {
  const openings = new Set<string>()
  const seen = new Set([0])
  const path = [0]
  while (path.length > 0) {
    const place = path.at(-1) ?? 0
    const choices = [
      neighbor(size, place, 'up'),
      neighbor(size, place, 'right'),
      neighbor(size, place, 'down'),
      neighbor(size, place, 'left'),
    ].filter((next) => next !== null && !seen.has(next))
    const next = choices[Math.floor(random() * choices.length)] ?? null
    if (next === null) {
      path.pop()
      continue
    }
    openings.add(openingKey(place, next))
    seen.add(next)
    path.push(next)
  }
  return { size, openings }
}

export function stepInMaze(
  maze: Maze,
  place: number,
  direction: Direction,
): number {
  const next = neighbor(maze.size, place, direction)
  return next !== null && isOpen(maze, place, next) ? next : place
}
