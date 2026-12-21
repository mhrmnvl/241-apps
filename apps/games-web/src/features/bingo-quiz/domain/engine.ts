import type {
  ChoiceKey,
  QuestionItem,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import type { TeamState } from '@/features/mystery-box/domain/types'
import {
  adjustBingoScore,
  awardBingoTeam,
  cancelBingoModal,
  findBingoLines,
  finishBingoGame,
  getBingoRankings,
  getWinningCellIndices,
  openBingoCell,
  pushBingoUndo,
  revealBingoAnswer,
  selectBingoTeam,
  undoBingoAction,
} from './controls'
import type { BingoCell, BingoConfig, BingoSession } from './types'

export {
  adjustBingoScore,
  cancelBingoModal,
  findBingoLines,
  finishBingoGame,
  getBingoRankings,
  getWinningCellIndices,
  openBingoCell,
  revealBingoAnswer,
  selectBingoTeam,
  undoBingoAction,
}

const CELL_POINTS = 100
const BINGO_LINE_BONUS = 300

function shuffleQuestions(
  items: QuestionItem[],
  random: () => number,
): QuestionItem[] {
  const copy = [...items]
  for (let i = copy.length - 1; i > 0; i -= 1) {
    const j = Math.floor(random() * (i + 1))
    const curr = copy[i]
    const swap = copy[j]
    if (curr && swap) {
      copy[i] = swap
      copy[j] = curr
    }
  }
  return copy
}

export function createBingoSession(
  pack: QuestionPack,
  config: BingoConfig,
  random: () => number = Math.random,
): BingoSession {
  const pool = config.shuffleQuestions
    ? shuffleQuestions(pack.questions, random)
    : [...pack.questions]
  const totalCells = config.gridSize * config.gridSize
  const fallback = pool[0]
  const cells: BingoCell[] = fallback
    ? Array.from({ length: totalCells }, (_, idx) => ({
        index: idx,
        number: idx + 1,
        ownerTeamId: null,
        blocked: false,
        question: pool[idx % pool.length] ?? fallback,
      }))
    : []
  const spareQuestions = pool.slice(totalCells)
  const teams: TeamState[] = config.teams.map((name, idx) => ({
    id: `team-${idx + 1}`,
    name: name.trim() || `Kelompok ${idx + 1}`,
    score: 0,
    colorIndex: idx,
  }))
  return {
    config,
    teams,
    activeTeamIndex: 0,
    cells,
    spareQuestions,
    spareCursor: 0,
    completedLines: [],
    activeModal: null,
    phase: 'PLAYING',
    undoStack: [],
  }
}

function applyCellResolution(
  session: BingoSession,
  cellIndex: number,
  isCorrect: boolean,
): {
  teams: TeamState[]
  cells: BingoCell[]
  spareCursor: number
  completedLines: string[]
  newLinesCount: number
  boardFull: boolean
} {
  const activeTeam = session.teams[session.activeTeamIndex]
  const activeId = activeTeam?.id ?? ''
  let spareCursor = session.spareCursor
  const cells = session.cells.map((cell) => {
    if (cell.index !== cellIndex) return cell
    if (isCorrect) return { ...cell, ownerTeamId: activeId }
    const spare = session.spareQuestions[spareCursor]
    if (spare) {
      spareCursor += 1
      return { ...cell, question: spare }
    }
    return { ...cell, blocked: true }
  })

  const allLines = findBingoLines(cells, session.config.gridSize, activeId)
  const prevSet = new Set(session.completedLines)
  const newlyCompleted = allLines.filter((l) => !prevSet.has(l.key))
  const completedLines = [
    ...session.completedLines,
    ...newlyCompleted.map((l) => l.key),
  ]
  const totalGain = isCorrect
    ? CELL_POINTS + newlyCompleted.length * BINGO_LINE_BONUS
    : 0
  const teams =
    totalGain > 0
      ? awardBingoTeam(session.teams, activeId, totalGain)
      : session.teams.map((t) => ({ ...t }))
  const boardFull = cells.every((c) => c.ownerTeamId !== null || c.blocked)

  return {
    teams,
    cells,
    spareCursor,
    completedLines,
    newLinesCount: newlyCompleted.length,
    boardFull,
  }
}

export function judgeBingoShort(
  session: BingoSession,
  isCorrect: boolean,
): BingoSession {
  if (!session.activeModal) return session
  const res = applyCellResolution(
    session,
    session.activeModal.cellIndex,
    isCorrect,
  )
  const done =
    res.boardFull ||
    (session.config.winMode === 'FIRST_LINE' && res.newLinesCount > 0)
  return {
    ...session,
    teams: res.teams,
    cells: res.cells,
    spareCursor: res.spareCursor,
    completedLines: res.completedLines,
    activeTeamIndex: done
      ? session.activeTeamIndex
      : (session.activeTeamIndex + 1) % session.teams.length,
    activeModal: null,
    phase: done ? 'FINISHED' : 'PLAYING',
    undoStack: pushBingoUndo(session),
  }
}

export function answerBingoChoice(
  session: BingoSession,
  key: ChoiceKey,
): BingoSession {
  if (!session.activeModal || session.activeModal.resolved) return session
  const cell = session.cells[session.activeModal.cellIndex]
  if (cell?.question.type !== 'MULTIPLE_CHOICE') return session
  const isCorrect = cell.question.correctKey === key
  const res = applyCellResolution(session, cell.index, isCorrect)
  return {
    ...session,
    teams: res.teams,
    cells: res.cells,
    spareCursor: res.spareCursor,
    completedLines: res.completedLines,
    activeModal: {
      ...session.activeModal,
      selectedChoice: key,
      resolved: true,
    },
    undoStack: pushBingoUndo(session),
  }
}

export function closeBingoResolved(session: BingoSession): BingoSession {
  if (!session.activeModal?.resolved) return session
  const boardFull = session.cells.every(
    (c) => c.ownerTeamId !== null || c.blocked,
  )
  const hasAnyLine = session.completedLines.length > 0
  const done =
    boardFull || (session.config.winMode === 'FIRST_LINE' && hasAnyLine)
  return {
    ...session,
    activeTeamIndex: done
      ? session.activeTeamIndex
      : (session.activeTeamIndex + 1) % session.teams.length,
    activeModal: null,
    phase: done ? 'FINISHED' : 'PLAYING',
  }
}
