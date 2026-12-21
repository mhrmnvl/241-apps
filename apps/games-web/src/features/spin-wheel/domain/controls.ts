import { getTeamRankings } from '@/features/mystery-box/domain/scoring'
import type {
  TeamRanking,
  TeamState,
} from '@/features/mystery-box/domain/types'
import type { SpinWheelSession, SpinWheelSnapshot } from './types'

const MAX_UNDO_STEPS = 30

export function pushSpinUndo(session: SpinWheelSession): SpinWheelSnapshot[] {
  const snap: SpinWheelSnapshot = {
    teams: session.teams.map((t) => ({ ...t })),
    activeTeamIndex: session.activeTeamIndex,
    nextQuestionIndex: session.nextQuestionIndex,
    spinCount: session.spinCount,
    phase: session.phase,
  }
  return [...session.undoStack, snap].slice(-MAX_UNDO_STEPS)
}

export function awardSpinTeam(
  teams: TeamState[],
  teamId: string,
  points: number,
): TeamState[] {
  return teams.map((t) =>
    t.id === teamId ? { ...t, score: Math.max(0, t.score + points) } : { ...t },
  )
}

export function adjustSpinScore(
  session: SpinWheelSession,
  teamId: string,
  delta: number,
): SpinWheelSession {
  if (!session.teams.some((t) => t.id === teamId)) return session
  return {
    ...session,
    teams: awardSpinTeam(session.teams, teamId, delta),
    undoStack: pushSpinUndo(session),
  }
}

export function selectSpinTeam(
  session: SpinWheelSession,
  teamId: string,
): SpinWheelSession {
  const idx = session.teams.findIndex((t) => t.id === teamId)
  if (idx < 0 || idx === session.activeTeamIndex) return session
  return {
    ...session,
    activeTeamIndex: idx,
    undoStack: pushSpinUndo(session),
  }
}

export function undoSpinAction(session: SpinWheelSession): SpinWheelSession {
  const last = session.undoStack[session.undoStack.length - 1]
  if (!last) return session
  return {
    ...session,
    teams: last.teams.map((t) => ({ ...t })),
    activeTeamIndex: last.activeTeamIndex,
    nextQuestionIndex: last.nextQuestionIndex,
    spinCount: last.spinCount,
    phase: last.phase,
    activeModal: null,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishSpinGame(session: SpinWheelSession): SpinWheelSession {
  return {
    ...session,
    activeModal: null,
    phase: 'FINISHED',
    undoStack: pushSpinUndo(session),
  }
}

export function getSpinRankings(session: SpinWheelSession): TeamRanking[] {
  return getTeamRankings(session.teams)
}

export function revealSpinAnswer(session: SpinWheelSession): SpinWheelSession {
  if (session.activeModal?.kind !== 'QUESTION') return session
  return {
    ...session,
    activeModal: { ...session.activeModal, revealed: true },
  }
}

export function cancelSpinModal(session: SpinWheelSession): SpinWheelSession {
  if (!session.activeModal) return session
  if (session.activeModal.kind === 'QUESTION' && session.activeModal.resolved)
    return session
  return { ...session, activeModal: null }
}

export function applySpinSurprise(
  session: SpinWheelSession,
  targetTeamId?: string,
): SpinWheelSession {
  if (session.activeModal?.kind !== 'SURPRISE') return session
  const activeTeam = session.teams[session.activeTeamIndex]
  if (!activeTeam) return session
  const kind = session.activeModal.surpriseKind
  let nextTeams: TeamState[] | null = null
  if (kind === 'BONUS') {
    nextTeams = awardSpinTeam(
      session.teams,
      activeTeam.id,
      session.config.basePoints,
    )
  } else if (kind === 'BOMB') {
    nextTeams = awardSpinTeam(
      session.teams,
      activeTeam.id,
      -Math.floor(session.config.basePoints / 2),
    )
  } else {
    const fallback = session.teams.find(
      (_, idx) => idx !== session.activeTeamIndex,
    )
    const target = targetTeamId
      ? session.teams.find(
          (t) => t.id === targetTeamId && t.id !== activeTeam.id,
        )
      : session.teams.length === 2
        ? fallback
        : undefined
    if (target) {
      nextTeams = session.teams.map((t) => {
        if (t.id === activeTeam.id) return { ...t, score: target.score }
        if (t.id === target.id) return { ...t, score: activeTeam.score }
        return { ...t }
      })
    }
  }
  if (!nextTeams) return session
  return {
    ...session,
    teams: nextTeams,
    activeTeamIndex: (session.activeTeamIndex + 1) % session.teams.length,
    spinCount: session.spinCount + 1,
    activeModal: null,
    undoStack: pushSpinUndo(session),
  }
}
