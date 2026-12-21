import type {
  ChoiceKey,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import type { TeamState } from '@/features/mystery-box/domain/types'
import { buildJeopardyColumns } from './board-builder'
import {
  adjustJeopardyScore,
  awardJeopardyTeam,
  cancelJeopardyModal,
  findJeopardyCell,
  finishJeopardyGame,
  getJeopardyRankings,
  pushJeopardyUndo,
  revealJeopardyAnswer,
  selectJeopardyTeam,
  undoJeopardyAction,
} from './controls'
import type {
  JeopardyCell,
  JeopardyColumn,
  JeopardyConfig,
  JeopardySession,
} from './types'

export {
  adjustJeopardyScore,
  cancelJeopardyModal,
  findJeopardyCell,
  finishJeopardyGame,
  getJeopardyRankings,
  revealJeopardyAnswer,
  selectJeopardyTeam,
  undoJeopardyAction,
}

export function createJeopardySession(
  packs: QuestionPack[],
  config: JeopardyConfig,
  random: () => number = Math.random,
): JeopardySession {
  const columns = buildJeopardyColumns(
    packs,
    config.rowsPerColumn,
    config.shuffleQuestions,
    config.enableDailyDouble,
    random,
  )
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
    columns,
    activeModal: null,
    phase: 'PLAYING',
    undoStack: [],
  }
}

export function openJeopardyCell(
  session: JeopardySession,
  cellId: string,
): JeopardySession {
  if (session.phase === 'FINISHED' || session.activeModal) return session
  const found = findJeopardyCell(session.columns, cellId)
  if (found?.cell.status !== 'CLOSED') return session
  return {
    ...session,
    activeModal: {
      cellId,
      columnTitle: found.column.title,
      revealed: false,
      selectedChoice: null,
      resolved: false,
    },
  }
}

function markCell(
  columns: JeopardyColumn[],
  cellId: string,
  outcome: 'CORRECT' | 'WRONG',
): JeopardyColumn[] {
  return columns.map((col) => ({
    ...col,
    cells: col.cells.map((c): JeopardyCell =>
      c.id === cellId ? { ...c, status: 'RESOLVED', outcome } : c,
    ),
  }))
}

function isBoardCleared(columns: JeopardyColumn[]): boolean {
  return columns.every((col) => col.cells.every((c) => c.status === 'RESOLVED'))
}

export function judgeJeopardyShort(
  session: JeopardySession,
  isCorrect: boolean,
): JeopardySession {
  if (!session.activeModal) return session
  const found = findJeopardyCell(session.columns, session.activeModal.cellId)
  if (!found) return session
  const pts = found.cell.points * (found.cell.isDailyDouble ? 2 : 1)
  const nextTeams = isCorrect
    ? awardJeopardyTeam(session.teams, session.activeTeamIndex, pts)
    : session.teams.map((t) => ({ ...t }))
  const nextCols = markCell(
    session.columns,
    found.cell.id,
    isCorrect ? 'CORRECT' : 'WRONG',
  )
  const done = isBoardCleared(nextCols)
  return {
    ...session,
    teams: nextTeams,
    columns: nextCols,
    activeTeamIndex: done
      ? session.activeTeamIndex
      : (session.activeTeamIndex + 1) % session.teams.length,
    activeModal: null,
    phase: done ? 'FINISHED' : 'PLAYING',
    undoStack: pushJeopardyUndo(session),
  }
}

export function answerJeopardyChoice(
  session: JeopardySession,
  key: ChoiceKey,
): JeopardySession {
  if (!session.activeModal || session.activeModal.resolved) return session
  const found = findJeopardyCell(session.columns, session.activeModal.cellId)
  if (found?.cell.question.type !== 'MULTIPLE_CHOICE') return session
  const isCorrect = found.cell.question.correctKey === key
  const pts = found.cell.points * (found.cell.isDailyDouble ? 2 : 1)
  const nextTeams = isCorrect
    ? awardJeopardyTeam(session.teams, session.activeTeamIndex, pts)
    : session.teams.map((t) => ({ ...t }))
  const nextCols = markCell(
    session.columns,
    found.cell.id,
    isCorrect ? 'CORRECT' : 'WRONG',
  )
  return {
    ...session,
    teams: nextTeams,
    columns: nextCols,
    activeModal: {
      ...session.activeModal,
      selectedChoice: key,
      resolved: true,
    },
    undoStack: pushJeopardyUndo(session),
  }
}

export function closeJeopardyResolved(
  session: JeopardySession,
): JeopardySession {
  if (!session.activeModal?.resolved) return session
  const done = isBoardCleared(session.columns)
  return {
    ...session,
    activeTeamIndex: done
      ? session.activeTeamIndex
      : (session.activeTeamIndex + 1) % session.teams.length,
    activeModal: null,
    phase: done ? 'FINISHED' : 'PLAYING',
  }
}
