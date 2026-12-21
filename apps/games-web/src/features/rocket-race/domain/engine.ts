import type {
  ChoiceKey,
  QuestionItem,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import {
  advanceTeamStep,
  finishRocketGame,
  getRocketRankings,
  nudgeRocketStep,
  pushRocketUndo,
  revealRocketAnswer,
  selectRocketTeam,
  undoRocketAction,
} from './controls'
import type { RocketRaceConfig, RocketRaceSession, RocketTeam } from './types'

export {
  finishRocketGame,
  getRocketRankings,
  nudgeRocketStep,
  revealRocketAnswer,
  selectRocketTeam,
  undoRocketAction,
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

export function createRocketRaceSession(
  pack: QuestionPack,
  config: RocketRaceConfig,
  random: () => number = Math.random,
): RocketRaceSession {
  const questions = config.shuffleQuestions
    ? shuffleQuestions(pack.questions, random)
    : [...pack.questions]
  const teams: RocketTeam[] = config.teams.map((name, idx) => ({
    id: `team-${idx + 1}`,
    name: name.trim() || `Kelompok ${idx + 1}`,
    steps: 0,
    streak: 0,
    colorIndex: idx,
  }))
  return {
    config,
    teams,
    activeTeamIndex: 0,
    questions,
    currentQuestionIndex: 0,
    revealed: false,
    selectedChoice: null,
    resolved: false,
    rebutanWinnerPending: false,
    phase: 'PLAYING',
    undoStack: [],
  }
}

function finalizeStep(
  session: RocketRaceSession,
  nextTeams: RocketTeam[],
  withUndo: boolean,
): RocketRaceSession {
  const nextIndex = session.currentQuestionIndex + 1
  const someoneWon = nextTeams.some(
    (t) => t.steps >= session.config.targetSteps,
  )
  const done = someoneWon || nextIndex >= session.questions.length
  return {
    ...session,
    teams: nextTeams,
    activeTeamIndex: done
      ? session.activeTeamIndex
      : (session.activeTeamIndex + 1) % session.teams.length,
    currentQuestionIndex: nextIndex,
    revealed: false,
    selectedChoice: null,
    resolved: false,
    rebutanWinnerPending: false,
    phase: done ? 'FINISHED' : 'PLAYING',
    undoStack: withUndo ? pushRocketUndo(session) : session.undoStack,
  }
}

export function judgeRocketShort(
  session: RocketRaceSession,
  isCorrect: boolean,
  winnerTeamId?: string,
): RocketRaceSession {
  if (session.phase === 'FINISHED') return session
  const activeId = session.teams[session.activeTeamIndex]?.id ?? ''
  const targetId = winnerTeamId || activeId
  const nextTeams = isCorrect
    ? advanceTeamStep(
        session.teams,
        targetId,
        session.config.targetSteps,
        session.config.turboStreak,
        session.config.mode === 'REBUTAN',
      ).teams
    : session.teams.map((t) =>
        t.id === activeId && session.config.mode === 'TURN'
          ? { ...t, streak: 0 }
          : { ...t },
      )
  return finalizeStep(session, nextTeams, true)
}

export function selectRocketChoice(
  session: RocketRaceSession,
  key: ChoiceKey,
): RocketRaceSession {
  if (session.phase === 'FINISHED' || session.resolved) return session
  const question = session.questions[session.currentQuestionIndex]
  if (question?.type !== 'MULTIPLE_CHOICE') return session
  const isCorrect = question.correctKey === key
  if (session.config.mode === 'REBUTAN') {
    return {
      ...session,
      selectedChoice: key,
      resolved: true,
      rebutanWinnerPending: isCorrect,
      undoStack: isCorrect ? session.undoStack : pushRocketUndo(session),
    }
  }
  const activeId = session.teams[session.activeTeamIndex]?.id ?? ''
  const nextTeams = isCorrect
    ? advanceTeamStep(
        session.teams,
        activeId,
        session.config.targetSteps,
        session.config.turboStreak,
        false,
      ).teams
    : session.teams.map((t) =>
        t.id === activeId ? { ...t, streak: 0 } : { ...t },
      )
  return {
    ...session,
    teams: nextTeams,
    selectedChoice: key,
    resolved: true,
    undoStack: pushRocketUndo(session),
  }
}

export function awardRocketRebutan(
  session: RocketRaceSession,
  teamId: string | null,
): RocketRaceSession {
  if (session.phase === 'FINISHED') return session
  const nextTeams = teamId
    ? advanceTeamStep(
        session.teams,
        teamId,
        session.config.targetSteps,
        session.config.turboStreak,
        true,
      ).teams
    : session.teams.map((t) => ({ ...t }))
  return finalizeStep(session, nextTeams, true)
}

export function closeRocketResolved(
  session: RocketRaceSession,
): RocketRaceSession {
  if (!session.resolved) return session
  return finalizeStep(session, session.teams, false)
}
