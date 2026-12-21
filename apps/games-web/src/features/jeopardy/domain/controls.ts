import { getTeamRankings } from '@/features/mystery-box/domain/scoring'
import type {
  TeamRanking,
  TeamState,
} from '@/features/mystery-box/domain/types'
import type {
  JeopardyCell,
  JeopardyColumn,
  JeopardySession,
  JeopardySnapshot,
} from './types'

const MAX_UNDO_STEPS = 30

export function pushJeopardyUndo(session: JeopardySession): JeopardySnapshot[] {
  const cellStates = session.columns.flatMap((col) =>
    col.cells.map((c) => ({ id: c.id, status: c.status, outcome: c.outcome })),
  )
  const snap: JeopardySnapshot = {
    teams: session.teams.map((t) => ({ ...t })),
    activeTeamIndex: session.activeTeamIndex,
    cellStates,
    phase: session.phase,
  }
  return [...session.undoStack, snap].slice(-MAX_UNDO_STEPS)
}

export function findJeopardyCell(
  columns: JeopardyColumn[],
  cellId: string,
): { column: JeopardyColumn; cell: JeopardyCell } | null {
  for (const column of columns) {
    const cell = column.cells.find((c) => c.id === cellId)
    if (cell) return { column, cell }
  }
  return null
}

export function awardJeopardyTeam(
  teams: TeamState[],
  idx: number,
  delta: number,
): TeamState[] {
  return teams.map((t, i) =>
    i === idx ? { ...t, score: Math.max(0, t.score + delta) } : { ...t },
  )
}

export function adjustJeopardyScore(
  session: JeopardySession,
  teamId: string,
  delta: number,
): JeopardySession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0) return session
  return {
    ...session,
    teams: awardJeopardyTeam(session.teams, idx, delta),
    undoStack: pushJeopardyUndo(session),
  }
}

export function selectJeopardyTeam(
  session: JeopardySession,
  teamId: string,
): JeopardySession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0 || idx === session.activeTeamIndex) return session
  return {
    ...session,
    activeTeamIndex: idx,
    undoStack: pushJeopardyUndo(session),
  }
}

export function revealJeopardyAnswer(
  session: JeopardySession,
): JeopardySession {
  if (!session.activeModal) return session
  return { ...session, activeModal: { ...session.activeModal, revealed: true } }
}

export function cancelJeopardyModal(session: JeopardySession): JeopardySession {
  if (!session.activeModal || session.activeModal.resolved) return session
  return { ...session, activeModal: null }
}

export function undoJeopardyAction(session: JeopardySession): JeopardySession {
  const last = session.undoStack[session.undoStack.length - 1]
  if (!last) return session
  const stateMap = new Map(last.cellStates.map((s) => [s.id, s]))
  const columns = session.columns.map((col) => ({
    ...col,
    cells: col.cells.map((cell) => {
      const prev = stateMap.get(cell.id)
      return prev
        ? { ...cell, status: prev.status, outcome: prev.outcome }
        : { ...cell }
    }),
  }))
  return {
    ...session,
    teams: last.teams.map((t) => ({ ...t })),
    activeTeamIndex: last.activeTeamIndex,
    columns,
    activeModal: null,
    phase: last.phase,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishJeopardyGame(session: JeopardySession): JeopardySession {
  return {
    ...session,
    activeModal: null,
    phase: 'FINISHED',
    undoStack: pushJeopardyUndo(session),
  }
}

export function getJeopardyRankings(session: JeopardySession): TeamRanking[] {
  return getTeamRankings(session.teams)
}
