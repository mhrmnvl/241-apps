import type { MysteryBoxSession, MysteryBoxSnapshot } from './types'

export const MAX_UNDO_HISTORY = 30

export function captureSnapshot(
  session: MysteryBoxSession,
): MysteryBoxSnapshot {
  return {
    teams: session.teams.map((t) => ({ ...t })),
    activeTeamIndex: session.activeTeamIndex,
    boxStates: session.boxes.map((b) => ({
      number: b.number,
      status: b.status,
      ...(b.outcome !== undefined ? { outcome: b.outcome } : {}),
    })),
    phase: session.phase,
  }
}

export function pushUndo(session: MysteryBoxSession): MysteryBoxSnapshot[] {
  const next = [...session.undoStack, captureSnapshot(session)]
  return next.length > MAX_UNDO_HISTORY
    ? next.slice(next.length - MAX_UNDO_HISTORY)
    : next
}

export function adjustTeamScore(
  session: MysteryBoxSession,
  teamId: string,
  delta: number,
): MysteryBoxSession {
  const target = session.teams.find((t) => t.id === teamId)
  if (!target) return session
  const nextScore = Math.max(0, target.score + delta)
  if (nextScore === target.score) return session
  const teams = session.teams.map((t) =>
    t.id === teamId ? { ...t, score: nextScore } : t,
  )
  return { ...session, undoStack: pushUndo(session), teams }
}

export function selectActiveTeam(
  session: MysteryBoxSession,
  teamId: string,
): MysteryBoxSession {
  const index = session.teams.findIndex((t) => t.id === teamId)
  if (index === -1 || index === session.activeTeamIndex) return session
  return { ...session, undoStack: pushUndo(session), activeTeamIndex: index }
}

export function undoLastAction(session: MysteryBoxSession): MysteryBoxSession {
  if (session.undoStack.length === 0) return session
  const previous = session.undoStack[session.undoStack.length - 1]
  if (!previous) return session
  const stateByNumber = new Map(
    previous.boxStates.map((entry) => [entry.number, entry]),
  )
  const boxes = session.boxes.map((box) => {
    const saved = stateByNumber.get(box.number)
    if (!saved) return box
    return {
      ...box,
      status: saved.status,
      outcome: saved.outcome,
    }
  })
  return {
    ...session,
    teams: previous.teams,
    activeTeamIndex: previous.activeTeamIndex,
    boxes,
    phase: previous.phase,
    activeModal: null,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishGame(session: MysteryBoxSession): MysteryBoxSession {
  if (session.phase === 'FINISHED') return session
  return {
    ...session,
    undoStack: pushUndo(session),
    activeModal: null,
    phase: 'FINISHED',
  }
}
