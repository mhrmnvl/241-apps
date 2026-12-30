const SIDE = 3
const EMPTY = SIDE * SIDE - 1
const SHUFFLE_MOVES = 60

export function canMove(tiles: number[], index: number): boolean {
  const empty = tiles.indexOf(EMPTY)
  const rows = Math.abs(Math.floor(empty / SIDE) - Math.floor(index / SIDE))
  const columns = Math.abs((empty % SIDE) - (index % SIDE))
  return rows + columns === 1
}

export function moveTile(tiles: number[], index: number): number[] {
  if (!canMove(tiles, index)) return tiles
  const empty = tiles.indexOf(EMPTY)
  return tiles.map((tile, place) => {
    if (place === empty) return tiles[index] ?? tile
    return place === index ? EMPTY : tile
  })
}

export function isSolved(tiles: number[]): boolean {
  return tiles.every((tile, index) => tile === index)
}

export function shuffleTiles(random: () => number = Math.random): number[] {
  let tiles = Array.from({ length: SIDE * SIDE }, (_, index) => index)
  let previous = -1
  for (let move = 0; move < SHUFFLE_MOVES || isSolved(tiles); move += 1) {
    const choices = tiles
      .map((_, index) => index)
      .filter((index) => index !== previous && canMove(tiles, index))
    const picked = choices[Math.floor(random() * choices.length)] ?? 0
    previous = tiles.indexOf(EMPTY)
    tiles = moveTile(tiles, picked)
  }
  return tiles
}
