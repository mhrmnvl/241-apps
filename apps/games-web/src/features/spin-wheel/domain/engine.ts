import type {
  ChoiceKey,
  QuestionItem,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import type { TeamState } from '@/features/mystery-box/domain/types'
import {
  adjustSpinScore,
  applySpinSurprise,
  awardSpinTeam,
  cancelSpinModal,
  finishSpinGame,
  getSpinRankings,
  pushSpinUndo,
  revealSpinAnswer,
  selectSpinTeam,
  undoSpinAction,
} from './controls'
import { getWheelSegments } from './segments'
import type {
  SpinWheelConfig,
  SpinWheelSession,
  WheelSegmentKind,
} from './types'

export {
  adjustSpinScore,
  applySpinSurprise,
  cancelSpinModal,
  finishSpinGame,
  getSpinRankings,
  getWheelSegments,
  revealSpinAnswer,
  selectSpinTeam,
  undoSpinAction,
}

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

function nextTurnIndex(session: SpinWheelSession): number {
  return (session.activeTeamIndex + 1) % session.teams.length
}

export function createSpinWheelSession(
  pack: QuestionPack,
  config: SpinWheelConfig,
  random: () => number = Math.random,
): SpinWheelSession {
  const pool = config.shuffleQuestions
    ? shuffleQuestions(pack.questions, random)
    : [...pack.questions]
  const selected =
    config.questionLimit !== null && config.questionLimit < pool.length
      ? pool.slice(0, config.questionLimit)
      : pool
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
    questions: selected,
    nextQuestionIndex: 0,
    spinCount: 0,
    activeModal: null,
    phase: 'PLAYING',
    undoStack: [],
  }
}

export function landOnSegment(
  session: SpinWheelSession,
  kind: WheelSegmentKind,
): SpinWheelSession {
  if (session.phase === 'FINISHED' || session.activeModal) return session
  if (kind === 'BONUS' || kind === 'BOMB' || kind === 'SWAP') {
    return {
      ...session,
      activeModal: { kind: 'SURPRISE', surpriseKind: kind },
    }
  }
  if (session.nextQuestionIndex >= session.questions.length) {
    return { ...session, phase: 'FINISHED' }
  }
  const multiplier = kind === 'QUESTION_3X' ? 3 : kind === 'QUESTION_2X' ? 2 : 1
  return {
    ...session,
    activeModal: {
      kind: 'QUESTION',
      segmentKind: kind,
      questionIndex: session.nextQuestionIndex,
      multiplier,
      revealed: false,
      selectedChoice: null,
      resolved: false,
      rebutanWinnerPending: false,
    },
  }
}

function completeSpinQuestion(
  session: SpinWheelSession,
  awardTeamId: string | null,
): SpinWheelSession {
  if (session.activeModal?.kind !== 'QUESTION') return session
  const question = session.questions[session.activeModal.questionIndex]
  if (!question) return session
  const points =
    (question.points ?? session.config.basePoints) *
    session.activeModal.multiplier
  const nextTeams = awardTeamId
    ? awardSpinTeam(session.teams, awardTeamId, points)
    : session.teams.map((t) => ({ ...t }))
  const nextIndex = session.nextQuestionIndex + 1
  const done = nextIndex >= session.questions.length
  return {
    ...session,
    teams: nextTeams,
    activeTeamIndex: done ? session.activeTeamIndex : nextTurnIndex(session),
    nextQuestionIndex: nextIndex,
    spinCount: session.spinCount + 1,
    activeModal: null,
    phase: done ? 'FINISHED' : 'PLAYING',
    undoStack: pushSpinUndo(session),
  }
}

export function judgeSpinShort(
  session: SpinWheelSession,
  isCorrect: boolean,
  winnerTeamId?: string,
): SpinWheelSession {
  const activeId = session.teams[session.activeTeamIndex]?.id ?? ''
  return completeSpinQuestion(
    session,
    isCorrect ? winnerTeamId || activeId : null,
  )
}

export function selectSpinChoice(
  session: SpinWheelSession,
  choiceKey: ChoiceKey,
): SpinWheelSession {
  if (session.activeModal?.kind !== 'QUESTION' || session.activeModal.resolved)
    return session
  const question = session.questions[session.activeModal.questionIndex]
  if (question?.type !== 'MULTIPLE_CHOICE') return session
  const isCorrect = question.correctKey === choiceKey
  if (session.activeModal.segmentKind === 'REBUTAN') {
    return {
      ...session,
      activeModal: {
        ...session.activeModal,
        selectedChoice: choiceKey,
        resolved: true,
        rebutanWinnerPending: isCorrect,
      },
      undoStack: isCorrect ? session.undoStack : pushSpinUndo(session),
    }
  }
  const points =
    (question.points ?? session.config.basePoints) *
    session.activeModal.multiplier
  const activeId = session.teams[session.activeTeamIndex]?.id ?? ''
  const nextTeams = isCorrect
    ? awardSpinTeam(session.teams, activeId, points)
    : session.teams.map((t) => ({ ...t }))
  return {
    ...session,
    teams: nextTeams,
    activeModal: {
      ...session.activeModal,
      selectedChoice: choiceKey,
      resolved: true,
    },
    undoStack: pushSpinUndo(session),
  }
}

export function awardRebutanWinner(
  session: SpinWheelSession,
  teamId: string | null,
): SpinWheelSession {
  return completeSpinQuestion(session, teamId)
}

export function closeResolvedSpinQuestion(
  session: SpinWheelSession,
): SpinWheelSession {
  if (session.activeModal?.kind !== 'QUESTION' || !session.activeModal.resolved)
    return session
  const nextIndex = session.nextQuestionIndex + 1
  const done = nextIndex >= session.questions.length
  return {
    ...session,
    activeTeamIndex: done ? session.activeTeamIndex : nextTurnIndex(session),
    nextQuestionIndex: nextIndex,
    spinCount: session.spinCount + 1,
    activeModal: null,
    phase: done ? 'FINISHED' : 'PLAYING',
  }
}
