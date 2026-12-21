import type {
  ChoiceKey,
  QuestionItem,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import type { TeamState } from '@/features/mystery-box/domain/types'
import {
  adjustBombTeam,
  adjustTimeBombScore,
  finishTimeBombGame,
  getTimeBombRankings,
  pushBombUndo,
  selectTimeBombTeam,
  undoTimeBombAction,
} from './controls'
import type { TimeBombConfig, TimeBombSession } from './types'

export {
  adjustTimeBombScore,
  finishTimeBombGame,
  getTimeBombRankings,
  selectTimeBombTeam,
  undoTimeBombAction,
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

export function createTimeBombSession(
  pack: QuestionPack,
  config: TimeBombConfig,
  random: () => number = Math.random,
): TimeBombSession {
  const questions = config.shuffleQuestions
    ? shuffleQuestions(pack.questions, random)
    : [...pack.questions]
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
    questions,
    currentQuestionIndex: 0,
    revealed: false,
    currentRound: 1,
    explodedTeamIndex: null,
    phase: 'READY',
    undoStack: [],
  }
}

export function startBombRound(session: TimeBombSession): TimeBombSession {
  if (session.phase !== 'READY') return session
  if (session.currentQuestionIndex >= session.questions.length) {
    return { ...session, phase: 'FINISHED' }
  }
  return {
    ...session,
    phase: 'TICKING',
    revealed: false,
    explodedTeamIndex: null,
  }
}

export function revealTimeBombAnswer(
  session: TimeBombSession,
): TimeBombSession {
  if (session.phase !== 'TICKING') return session
  return { ...session, revealed: true }
}

function resolveQuestionStep(
  session: TimeBombSession,
  isCorrect: boolean,
): TimeBombSession {
  if (session.phase !== 'TICKING') return session
  const question = session.questions[session.currentQuestionIndex]
  if (!question) return { ...session, phase: 'FINISHED' }
  const points = question.points ?? session.config.basePoints
  const nextTeams = isCorrect
    ? adjustBombTeam(session.teams, session.activeTeamIndex, points)
    : session.teams.map((t) => ({ ...t }))
  const nextTeamIndex = isCorrect
    ? (session.activeTeamIndex + 1) % session.teams.length
    : session.activeTeamIndex
  const nextQ = session.currentQuestionIndex + 1
  const outOfQuestions = nextQ >= session.questions.length
  return {
    ...session,
    teams: nextTeams,
    activeTeamIndex: nextTeamIndex,
    currentQuestionIndex: nextQ,
    revealed: false,
    phase: outOfQuestions ? 'FINISHED' : 'TICKING',
    undoStack: pushBombUndo(session),
  }
}

export function judgeTimeBombShort(
  session: TimeBombSession,
  isCorrect: boolean,
): TimeBombSession {
  return resolveQuestionStep(session, isCorrect)
}

export function answerTimeBombChoice(
  session: TimeBombSession,
  key: ChoiceKey,
): TimeBombSession {
  const question = session.questions[session.currentQuestionIndex]
  if (question?.type !== 'MULTIPLE_CHOICE') return session
  return resolveQuestionStep(session, question.correctKey === key)
}

export function triggerBombExplosion(
  session: TimeBombSession,
): TimeBombSession {
  if (session.phase !== 'TICKING') return session
  const nextTeams = adjustBombTeam(
    session.teams,
    session.activeTeamIndex,
    -session.config.bombPenalty,
  )
  return {
    ...session,
    teams: nextTeams,
    explodedTeamIndex: session.activeTeamIndex,
    revealed: false,
    phase: 'EXPLODED',
    undoStack: pushBombUndo(session),
  }
}

export function proceedAfterExplosion(
  session: TimeBombSession,
): TimeBombSession {
  if (session.phase !== 'EXPLODED') return session
  const reachedMaxRounds =
    session.config.totalRounds !== null &&
    session.currentRound >= session.config.totalRounds
  const outOfQuestions =
    session.currentQuestionIndex >= session.questions.length
  if (reachedMaxRounds || outOfQuestions) {
    return { ...session, phase: 'FINISHED' }
  }
  return {
    ...session,
    currentRound: session.currentRound + 1,
    activeTeamIndex: (session.activeTeamIndex + 1) % session.teams.length,
    explodedTeamIndex: null,
    revealed: false,
    phase: 'READY',
  }
}
