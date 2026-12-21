import { getTeamRankings } from '@/features/mystery-box/domain/scoring'
import type {
  TeamRanking,
  TeamState,
} from '@/features/mystery-box/domain/types'
import type { TimeBombSession, TimeBombSnapshot } from './types'

const MAX_UNDO_STEPS = 30

export function pushBombUndo(session: TimeBombSession): TimeBombSnapshot[] {
  const snap: TimeBombSnapshot = {
    teams: session.teams.map((t) => ({ ...t })),
    activeTeamIndex: session.activeTeamIndex,
    currentRound: session.currentRound,
    currentQuestionIndex: session.currentQuestionIndex,
    explodedTeamIndex: session.explodedTeamIndex,
    phase: session.phase,
  }
  return [...session.undoStack, snap].slice(-MAX_UNDO_STEPS)
}

export function adjustBombTeam(
  teams: TeamState[],
  idx: number,
  delta: number,
): TeamState[] {
  return teams.map((t, i) =>
    i === idx ? { ...t, score: Math.max(0, t.score + delta) } : { ...t },
  )
}

export function adjustTimeBombScore(
  session: TimeBombSession,
  teamId: string,
  delta: number,
): TimeBombSession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0) return session
  return {
    ...session,
    teams: adjustBombTeam(session.teams, idx, delta),
    undoStack: pushBombUndo(session),
  }
}

export function selectTimeBombTeam(
  session: TimeBombSession,
  teamId: string,
): TimeBombSession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0 || idx === session.activeTeamIndex) return session
  return {
    ...session,
    activeTeamIndex: idx,
    undoStack: pushBombUndo(session),
  }
}

export function undoTimeBombAction(session: TimeBombSession): TimeBombSession {
  const last = session.undoStack[session.undoStack.length - 1]
  if (!last) return session
  return {
    ...session,
    teams: last.teams.map((t) => ({ ...t })),
    activeTeamIndex: last.activeTeamIndex,
    currentRound: last.currentRound,
    currentQuestionIndex: last.currentQuestionIndex,
    explodedTeamIndex: last.explodedTeamIndex,
    revealed: false,
    phase: last.phase,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishTimeBombGame(session: TimeBombSession): TimeBombSession {
  return {
    ...session,
    phase: 'FINISHED',
    undoStack: pushBombUndo(session),
  }
}

export function getTimeBombRankings(session: TimeBombSession): TeamRanking[] {
  return getTeamRankings(session.teams)
}
