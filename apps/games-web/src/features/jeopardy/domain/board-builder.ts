import type {
  QuestionItem,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import type { JeopardyColumn } from './types'

function shuffle<T>(items: T[], random: () => number): T[] {
  const copy = [...items]
  for (let i = copy.length - 1; i > 0; i -= 1) {
    const j = Math.floor(random() * (i + 1))
    const curr = copy[i]
    const swap = copy[j]
    if (curr !== undefined && swap !== undefined) {
      copy[i] = swap
      copy[j] = curr
    }
  }
  return copy
}

export function buildJeopardyColumns(
  packs: QuestionPack[],
  rowsPerColumn: number,
  shuffleQuestions: boolean,
  enableDailyDouble: boolean,
  random: () => number,
): JeopardyColumn[] {
  let columns: JeopardyColumn[]
  if (packs.length === 1 && packs[0]) {
    const pool = shuffleQuestions
      ? shuffle(packs[0].questions, random)
      : [...packs[0].questions]
    const colCount = Math.min(
      4,
      Math.max(1, Math.ceil(pool.length / rowsPerColumn)),
    )
    const buckets: QuestionItem[][] = Array.from({ length: colCount }, () => [])
    pool.slice(0, colCount * rowsPerColumn).forEach((q, idx) => {
      buckets[idx % colCount]?.push(q)
    })
    columns = buckets
      .filter((b) => b.length > 0)
      .map((questions, cIdx) => ({
        id: `col-${cIdx}`,
        title: `Kategori ${String.fromCharCode(65 + cIdx)}`,
        cells: questions.map((question, rIdx) => ({
          id: `c${cIdx}-r${rIdx}`,
          rowIndex: rIdx,
          points: (rIdx + 1) * 100,
          isDailyDouble: false,
          question,
          status: 'CLOSED',
        })),
      }))
  } else {
    columns = packs
      .filter((p) => p.questions.length > 0)
      .slice(0, 5)
      .map((pack, cIdx) => {
        const pool = shuffleQuestions
          ? shuffle(pack.questions, random)
          : [...pack.questions]
        return {
          id: `col-${cIdx}`,
          title: pack.subject.trim() || pack.title,
          cells: pool.slice(0, rowsPerColumn).map((question, rIdx) => ({
            id: `c${cIdx}-r${rIdx}`,
            rowIndex: rIdx,
            points: (rIdx + 1) * 100,
            isDailyDouble: false,
            question,
            status: 'CLOSED',
          })),
        }
      })
  }

  if (enableDailyDouble) {
    const allCells = columns.flatMap((c) => c.cells)
    const ddCount = allCells.length >= 12 ? 2 : 1
    const pickedIds = new Set(
      shuffle(allCells, random)
        .slice(0, ddCount)
        .map((c) => c.id),
    )
    for (const col of columns) {
      for (const cell of col.cells) {
        if (pickedIds.has(cell.id)) cell.isDailyDouble = true
      }
    }
  }
  return columns
}
