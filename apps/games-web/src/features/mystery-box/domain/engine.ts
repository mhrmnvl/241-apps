import type {
  ChoiceKey,
  QuestionPack,
} from '@/features/question-bank/domain/types'
import { generateBoard } from './board-generator'
import {
  MAX_UNDO_HISTORY,
  adjustTeamScore,
  finishGame,
  pushUndo,
  selectActiveTeam,
  undoLastAction,
} from './controls'
import {
  awardActiveTeam,
  getTeamRankings,
  resolveSurpriseTeams,
} from './scoring'
import type {
  BoxCell,
  GamePhase,
  MysteryBoxConfig,
  MysteryBoxSession,
  TeamState,
} from './types'

export {
  MAX_UNDO_HISTORY,
  adjustTeamScore,
  finishGame,
  getTeamRankings,
  selectActiveTeam,
  undoLastAction,
}

function nextPhase(boxes: BoxCell[]): GamePhase {
  return boxes.every((b) => b.status === 'RESOLVED') ? 'FINISHED' : 'PLAYING'
}

function nextTeamIndex(session: MysteryBoxSession): number {
  return (session.activeTeamIndex + 1) % session.teams.length
}

function resolveBoxList(
  boxes: BoxCell[],
  boxNumber: number,
  outcome: 'CORRECT' | 'WRONG' | 'SURPRISE',
): BoxCell[] {
  return boxes.map((box) =>
    box.number === boxNumber ? { ...box, status: 'RESOLVED', outcome } : box,
  )
}

export function createMysteryBoxSession(
  pack: QuestionPack,
  config: MysteryBoxConfig,
  random?: () => number,
): MysteryBoxSession {
  const teams: TeamState[] = config.teams.map((rawName, idx) => ({
    id: `team-${idx + 1}`,
    name: rawName.trim() || `Tim ${idx + 1}`,
    score: 0,
    colorIndex: idx,
  }))
  const boxes = generateBoard(pack.questions, {
    questionLimit: config.questionLimit,
    shuffleBoxes: config.shuffleBoxes,
    enableSurprises: config.enableSurprises,
    random,
  })
  return {
    config: { ...config, teams: teams.map((t) => t.name) },
    teams,
    activeTeamIndex: 0,
    boxes,
    phase: 'PLAYING',
    activeModal: null,
    undoStack: [],
  }
}

export function openBox(
  session: MysteryBoxSession,
  boxNumber: number,
): MysteryBoxSession {
  if (session.phase !== 'PLAYING' || session.activeModal !== null) {
    return session
  }
  const box = session.boxes.find((b) => b.number === boxNumber)
  if (!box || box.status === 'RESOLVED') return session
  return {
    ...session,
    activeModal:
      box.kind === 'QUESTION'
        ? {
            kind: 'QUESTION',
            boxNumber,
            revealed: false,
            selectedChoice: null,
            resolved: false,
          }
        : { kind: 'SURPRISE', boxNumber },
  }
}

export function cancelOpenBox(session: MysteryBoxSession): MysteryBoxSession {
  if (!session.activeModal) return session
  if (session.activeModal.kind === 'QUESTION' && session.activeModal.resolved) {
    return closeResolvedModal(session)
  }
  return { ...session, activeModal: null }
}

export function revealShortAnswer(
  session: MysteryBoxSession,
): MysteryBoxSession {
  if (session.activeModal?.kind !== 'QUESTION') return session
  return {
    ...session,
    activeModal: { ...session.activeModal, revealed: true },
  }
}

export function judgeShortAnswer(
  session: MysteryBoxSession,
  isCorrect: boolean,
): MysteryBoxSession {
  if (session.activeModal?.kind !== 'QUESTION') return session
  const box = session.boxes.find(
    (b) => b.number === session.activeModal?.boxNumber,
  )
  if (box?.kind !== 'QUESTION') return session
  const points = isCorrect
    ? (box.question.points ?? session.config.basePoints)
    : 0
  const boxes = resolveBoxList(
    session.boxes,
    box.number,
    isCorrect ? 'CORRECT' : 'WRONG',
  )
  return {
    ...session,
    undoStack: pushUndo(session),
    teams: awardActiveTeam(session.teams, session.activeTeamIndex, points),
    boxes,
    activeTeamIndex: nextTeamIndex(session),
    activeModal: null,
    phase: nextPhase(boxes),
  }
}

export function answerMultipleChoice(
  session: MysteryBoxSession,
  key: ChoiceKey,
): MysteryBoxSession {
  if (
    session.activeModal?.kind !== 'QUESTION' ||
    session.activeModal.resolved
  ) {
    return session
  }
  const box = session.boxes.find(
    (b) => b.number === session.activeModal?.boxNumber,
  )
  if (box?.kind !== 'QUESTION' || box.question.type !== 'MULTIPLE_CHOICE') {
    return session
  }
  const isCorrect = key === box.question.correctKey
  const points = isCorrect
    ? (box.question.points ?? session.config.basePoints)
    : 0
  return {
    ...session,
    undoStack: pushUndo(session),
    teams: awardActiveTeam(session.teams, session.activeTeamIndex, points),
    boxes: resolveBoxList(
      session.boxes,
      box.number,
      isCorrect ? 'CORRECT' : 'WRONG',
    ),
    activeModal: {
      ...session.activeModal,
      revealed: true,
      selectedChoice: key,
      resolved: true,
    },
  }
}

export function closeResolvedModal(
  session: MysteryBoxSession,
): MysteryBoxSession {
  if (
    session.activeModal?.kind !== 'QUESTION' ||
    !session.activeModal.resolved
  ) {
    return session
  }
  return {
    ...session,
    activeModal: null,
    activeTeamIndex: nextTeamIndex(session),
    phase: nextPhase(session.boxes),
  }
}

export function applySurprise(
  session: MysteryBoxSession,
  targetTeamId?: string,
): MysteryBoxSession {
  if (session.activeModal?.kind !== 'SURPRISE') return session
  const box = session.boxes.find(
    (b) => b.number === session.activeModal?.boxNumber,
  )
  if (box?.kind !== 'SURPRISE') return session
  const teams = resolveSurpriseTeams(session, box.surpriseKind, targetTeamId)
  if (!teams) return session
  const boxes = resolveBoxList(session.boxes, box.number, 'SURPRISE')
  return {
    ...session,
    undoStack: pushUndo(session),
    teams,
    boxes,
    activeTeamIndex: nextTeamIndex(session),
    activeModal: null,
    phase: nextPhase(boxes),
  }
}
