export type Mark = 'player' | 'computer'
export type Board = (Mark | null)[]

const LINES = [
  [0, 1, 2],
  [3, 4, 5],
  [6, 7, 8],
  [0, 3, 6],
  [1, 4, 7],
  [2, 5, 8],
  [0, 4, 8],
  [2, 4, 6],
]
const FAVORITES = [4, 0, 2, 6, 8, 1, 3, 5, 7]

export function winnerOf(board: Board): Mark | null {
  for (const [first = 0, ...rest] of LINES) {
    const mark = board[first]
    if (mark && rest.every((place) => board[place] === mark)) return mark
  }
  return null
}

function finishingMove(board: Board, mark: Mark): number {
  return board.findIndex(
    (place, index) =>
      place === null &&
      winnerOf(board.map((item, at) => (at === index ? mark : item))) === mark,
  )
}

export function computerMove(board: Board): number {
  const win = finishingMove(board, 'computer')
  if (win >= 0) return win
  const block = finishingMove(board, 'player')
  if (block >= 0) return block
  return FAVORITES.find((place) => board[place] === null) ?? -1
}
