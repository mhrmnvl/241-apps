import { getTeamRankings } from '@/features/mystery-box/domain/scoring'
import type { TeamRanking } from '@/features/mystery-box/domain/types'
import type { RocketRaceSession, RocketRaceSnapshot, RocketTeam } from './types'

const MAX_UNDO_STEPS = 30

export function pushRocketUndo(
  session: RocketRaceSession,
): RocketRaceSnapshot[] {
  const snap: RocketRaceSnapshot = {
    teams: session.teams.map((t) => ({ ...t })),
    activeTeamIndex: session.activeTeamIndex,
    currentQuestionIndex: session.currentQuestionIndex,
    phase: session.phase,
  }
  return [...session.undoStack, snap].slice(-MAX_UNDO_STEPS)
}

export function advanceTeamStep(
  teams: RocketTeam[],
  teamId: string,
  targetSteps: number,
  turboStreak: boolean,
  resetOthersStreak: boolean,
): { teams: RocketTeam[]; gained: number } {
  let gained = 0
  const next = teams.map((t) => {
    if (t.id !== teamId) {
      return resetOthersStreak ? { ...t, streak: 0 } : { ...t }
    }
    const nextStreak = t.streak + 1
    gained = turboStreak && nextStreak >= 2 ? 2 : 1
    return {
      ...t,
      streak: nextStreak,
      steps: Math.min(targetSteps, t.steps + gained),
    }
  })
  return { teams: next, gained }
}

export function nudgeRocketStep(
  session: RocketRaceSession,
  teamId: string,
  delta: number,
): RocketRaceSession {
  if (!session.teams.some((t) => t.id === teamId)) return session
  const nextTeams = session.teams.map((t) =>
    t.id === teamId
      ? {
          ...t,
          steps: Math.max(
            0,
            Math.min(session.config.targetSteps, t.steps + delta),
          ),
        }
      : { ...t },
  )
  const winnerReached = nextTeams.some(
    (t) => t.steps >= session.config.targetSteps,
  )
  return {
    ...session,
    teams: nextTeams,
    phase: winnerReached ? 'FINISHED' : session.phase,
    undoStack: pushRocketUndo(session),
  }
}

export function selectRocketTeam(
  session: RocketRaceSession,
  teamId: string,
): RocketRaceSession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0 || idx === session.activeTeamIndex) return session
  return {
    ...session,
    activeTeamIndex: idx,
    undoStack: pushRocketUndo(session),
  }
}

export function revealRocketAnswer(
  session: RocketRaceSession,
): RocketRaceSession {
  if (session.phase === 'FINISHED') return session
  return { ...session, revealed: true }
}

export function undoRocketAction(
  session: RocketRaceSession,
): RocketRaceSession {
  const last = session.undoStack[session.undoStack.length - 1]
  if (!last) return session
  return {
    ...session,
    teams: last.teams.map((t) => ({ ...t })),
    activeTeamIndex: last.activeTeamIndex,
    currentQuestionIndex: last.currentQuestionIndex,
    revealed: false,
    selectedChoice: null,
    resolved: false,
    rebutanWinnerPending: false,
    phase: last.phase,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishRocketGame(
  session: RocketRaceSession,
): RocketRaceSession {
  return {
    ...session,
    phase: 'FINISHED',
    undoStack: pushRocketUndo(session),
  }
}

export function getRocketRankings(session: RocketRaceSession): TeamRanking[] {
  return getTeamRankings(
    session.teams.map((t) => ({
      id: t.id,
      name: t.name,
      score: t.steps,
      colorIndex: t.colorIndex,
    })),
  )
}
