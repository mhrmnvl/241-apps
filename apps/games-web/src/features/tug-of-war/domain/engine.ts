import type {
  ChoiceKey,
  QuestionItem,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import { getTeamRankings } from '@/features/mystery-box/domain/scoring'
import type { TeamRanking } from '@/features/mystery-box/domain/types'
import type {
  TugOfWarConfig,
  TugOfWarSession,
  TugOfWarSnapshot,
  TugSide,
} from './types'

const MAX_UNDO_STEPS = 30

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

function pushUndo(session: TugOfWarSession): TugOfWarSnapshot[] {
  const snap: TugOfWarSnapshot = {
    ropePosition: session.ropePosition,
    activeSide: session.activeSide,
    currentQuestionIndex: session.currentQuestionIndex,
    phase: session.phase,
  }
  return [...session.undoStack, snap].slice(-MAX_UNDO_STEPS)
}

function flipSide(side: TugSide): TugSide {
  return side === 'LEFT' ? 'RIGHT' : 'LEFT'
}

function clampRope(pos: number, target: number): number {
  return Math.max(-target, Math.min(target, pos))
}

export function createTugOfWarSession(
  pack: QuestionPack,
  config: TugOfWarConfig,
  random: () => number = Math.random,
): TugOfWarSession {
  const questions = config.shuffleQuestions
    ? shuffleQuestions(pack.questions, random)
    : [...pack.questions]
  return {
    config: {
      ...config,
      leftTeamName: config.leftTeamName.trim() || 'Kubu Kiri',
      rightTeamName: config.rightTeamName.trim() || 'Kubu Kanan',
    },
    ropePosition: 0,
    activeSide: 'LEFT',
    questions,
    currentQuestionIndex: 0,
    revealed: false,
    selectedChoice: null,
    resolved: false,
    rebutanPullPending: false,
    phase: 'PLAYING',
    undoStack: [],
  }
}

function finishTurnStep(
  session: TugOfWarSession,
  nextPos: number,
  withUndo: boolean,
): TugOfWarSession {
  const clamped = clampRope(nextPos, session.config.targetPulls)
  const nextIndex = session.currentQuestionIndex + 1
  const won = Math.abs(clamped) >= session.config.targetPulls
  const done = won || nextIndex >= session.questions.length
  return {
    ...session,
    ropePosition: clamped,
    activeSide: done ? session.activeSide : flipSide(session.activeSide),
    currentQuestionIndex: nextIndex,
    revealed: false,
    selectedChoice: null,
    resolved: false,
    rebutanPullPending: false,
    phase: done ? 'FINISHED' : 'PLAYING',
    undoStack: withUndo ? pushUndo(session) : session.undoStack,
  }
}

export function awardTugPull(
  session: TugOfWarSession,
  side: TugSide | null,
): TugOfWarSession {
  if (session.phase === 'FINISHED') return session
  const delta = side === 'LEFT' ? -1 : side === 'RIGHT' ? 1 : 0
  return finishTurnStep(session, session.ropePosition + delta, true)
}

export function judgeTugTurnShort(
  session: TugOfWarSession,
  isCorrect: boolean,
): TugOfWarSession {
  if (session.phase === 'FINISHED') return session
  const delta = !isCorrect ? 0 : session.activeSide === 'LEFT' ? -1 : 1
  return finishTurnStep(session, session.ropePosition + delta, true)
}

export function selectTugChoice(
  session: TugOfWarSession,
  key: ChoiceKey,
): TugOfWarSession {
  if (session.phase === 'FINISHED' || session.resolved) return session
  const question = session.questions[session.currentQuestionIndex]
  if (question?.type !== 'MULTIPLE_CHOICE') return session
  const isCorrect = question.correctKey === key
  if (session.config.mode === 'REBUTAN') {
    return {
      ...session,
      selectedChoice: key,
      resolved: true,
      rebutanPullPending: isCorrect,
      undoStack: isCorrect ? session.undoStack : pushUndo(session),
    }
  }
  const delta = !isCorrect ? 0 : session.activeSide === 'LEFT' ? -1 : 1
  return {
    ...session,
    ropePosition: clampRope(
      session.ropePosition + delta,
      session.config.targetPulls,
    ),
    selectedChoice: key,
    resolved: true,
    undoStack: pushUndo(session),
  }
}

export function closeTugResolved(session: TugOfWarSession): TugOfWarSession {
  if (!session.resolved) return session
  return finishTurnStep(session, session.ropePosition, false)
}

export function revealTugAnswer(session: TugOfWarSession): TugOfWarSession {
  if (session.phase === 'FINISHED') return session
  return { ...session, revealed: true }
}

export function nudgeTugRope(
  session: TugOfWarSession,
  delta: number,
): TugOfWarSession {
  const clamped = clampRope(
    session.ropePosition + delta,
    session.config.targetPulls,
  )
  const won = Math.abs(clamped) >= session.config.targetPulls
  return {
    ...session,
    ropePosition: clamped,
    phase: won ? 'FINISHED' : session.phase,
    undoStack: pushUndo(session),
  }
}

export function undoTugAction(session: TugOfWarSession): TugOfWarSession {
  const last = session.undoStack[session.undoStack.length - 1]
  if (!last) return session
  return {
    ...session,
    ropePosition: last.ropePosition,
    activeSide: last.activeSide,
    currentQuestionIndex: last.currentQuestionIndex,
    revealed: false,
    selectedChoice: null,
    resolved: false,
    rebutanPullPending: false,
    phase: last.phase,
    undoStack: session.undoStack.slice(0, -1),
  }
}

export function finishTugGame(session: TugOfWarSession): TugOfWarSession {
  return {
    ...session,
    phase: 'FINISHED',
    undoStack: pushUndo(session),
  }
}

export function getTugRankings(session: TugOfWarSession): TeamRanking[] {
  return getTeamRankings([
    {
      id: 'left',
      name: session.config.leftTeamName,
      score: Math.max(0, -session.ropePosition),
      colorIndex: 0,
    },
    {
      id: 'right',
      name: session.config.rightTeamName,
      score: Math.max(0, session.ropePosition),
      colorIndex: 1,
    },
  ])
}
