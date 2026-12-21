import { getTeamRankings } from '@/features/mystery-box/domain/scoring'
import type {
  TeamRanking,
  TeamState,
} from '@/features/mystery-box/domain/types'
import type { BingoCell, BingoSession, BingoSnapshot } from './types'

const MAX_UNDO_STEPS = 30

export interface BingoLineMatch {
  key: string
  indices: number[]
}

export function findBingoLines(
  cells: BingoCell[],
  size: number,
  teamId: string,
): BingoLineMatch[] {
  const matches: BingoLineMatch[] = []
  for (let r = 0; r < size; r += 1) {
    const indices = Array.from({ length: size }, (_, c) => r * size + c)
    if (indices.every((i) => cells[i]?.ownerTeamId === teamId)) {
      matches.push({ key: `${teamId}:row-${r}`, indices })
    }
  }
  for (let c = 0; c < size; c += 1) {
    const indices = Array.from({ length: size }, (_, r) => r * size + c)
    if (indices.every((i) => cells[i]?.ownerTeamId === teamId)) {
      matches.push({ key: `${teamId}:col-${c}`, indices })
    }
  }
  const mainDiag = Array.from({ length: size }, (_, i) => i * size + i)
  if (mainDiag.every((i) => cells[i]?.ownerTeamId === teamId)) {
    matches.push({ key: `${teamId}:diag-main`, indices: mainDiag })
  }
  const antiDiag = Array.from(
    { length: size },
    (_, i) => i * size + (size - 1 - i),
  )
  if (antiDiag.every((i) => cells[i]?.ownerTeamId === teamId)) {
    matches.push({ key: `${teamId}:diag-anti`, indices: antiDiag })
  }
  return matches
}

export function getWinningCellIndices(session: BingoSession): Set<number> {
  const set = new Set<number>()
  for (const team of session.teams) {
    for (const line of findBingoLines(
      session.cells,
      session.config.gridSize,
      team.id,
    )) {
      for (const idx of line.indices) set.add(idx)
    }
  }
  return set
}

export function pushBingoUndo(session: BingoSession): BingoSnapshot[] {
  const snap: BingoSnapshot = {
    teams: session.teams.map((t) => ({ ...t })),
    activeTeamIndex: session.activeTeamIndex,
    cellStates: session.cells.map((c) => ({
      index: c.index,
      ownerTeamId: c.ownerTeamId,
      blocked: c.blocked,
    })),
    spareCursor: session.spareCursor,
    completedLines: [...session.completedLines],
    phase: session.phase,
  }
  return [...session.undoStack, snap].slice(-MAX_UNDO_STEPS)
}

export function awardBingoTeam(
  teams: TeamState[],
  teamId: string,
  delta: number,
): TeamState[] {
  return teams.map((t) =>
    t.id === teamId ? { ...t, score: Math.max(0, t.score + delta) } : { ...t },
  )
}

export function adjustBingoScore(
  session: BingoSession,
  teamId: string,
  delta: number,
): BingoSession {
  if (!session.teams.some((t) => t.id === teamId)) return session
  return {
    ...session,
    teams: awardBingoTeam(session.teams, teamId, delta),
    undoStack: pushBingoUndo(session),
  }
}

export function selectBingoTeam(
  session: BingoSession,
  teamId: string,
): BingoSession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0 || idx === session.activeTeamIndex) return session
  return {
    ...session,
    activeTeamIndex: idx,
    undoStack: pushBingoUndo(session),
  }
}

export function revealBingoAnswer(session: BingoSession): BingoSession {
  if (!session.activeModal) return session
  return { ...session, activeModal: { ...session.activeModal, revealed: true } }
}

export function cancelBingoModal(session: BingoSession): BingoSession {
  if (!session.activeModal || session.activeModal.resolved) return session
  return { ...session, activeModal: null }
}

export function undoBingoAction(session: BingoSession): BingoSession {
  const last = session.undoStack[session.undoStack.length - 1]
  if (!last) return session
  const stateMap = new Map(last.cellStates.map((s) => [s.index, s]))
  const cells = session.cells.map((cell) => {
    const prev = stateMap.get(cell.index)
    return prev
      ? { ...cell, ownerTeamId: prev.ownerTeamId, blocked: prev.blocked }
      : { ...cell }
  })
  return {
    ...session,
    teams: last.teams.map((t) => ({ ...t })),
    activeTeamIndex: last.activeTeamIndex,
    cells,
    spareCursor: last.spareCursor,
    completedLines: [...last.completedLines],
    activeModal: null,
    phase: last.phase,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishBingoGame(session: BingoSession): BingoSession {
  return {
    ...session,
    activeModal: null,
    phase: 'FINISHED',
    undoStack: pushBingoUndo(session),
  }
}

export function getBingoRankings(session: BingoSession): TeamRanking[] {
  return getTeamRankings(session.teams)
}

export function openBingoCell(
  session: BingoSession,
  cellIndex: number,
): BingoSession {
  if (session.phase === 'FINISHED' || session.activeModal) return session
  const cell = session.cells[cellIndex]
  if (cell?.ownerTeamId !== null || cell.blocked) return session
  return {
    ...session,
    activeModal: {
      cellIndex,
      revealed: false,
      selectedChoice: null,
      resolved: false,
    },
  }
}
