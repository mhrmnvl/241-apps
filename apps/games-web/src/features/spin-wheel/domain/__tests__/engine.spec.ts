import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  applySpinSurprise,
  awardRebutanWinner,
  closeResolvedSpinQuestion,
  createSpinWheelSession,
  getWheelSegments,
  judgeSpinShort,
  landOnSegment,
  selectSpinChoice,
  undoSpinAction,
} from '../engine'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'pack-spin',
    title: 'Paket IPA',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      {
        id: 'q1',
        type: 'SHORT_ANSWER',
        prompt: 'Simbol kimia air?',
        answer: 'H2O',
      },
      {
        id: 'q2',
        type: 'MULTIPLE_CHOICE',
        prompt: 'Planet merah?',
        options: [
          { key: 'A', text: 'Venus' },
          { key: 'B', text: 'Mars' },
        ],
        correctKey: 'B',
      },
      {
        id: 'q3',
        type: 'SHORT_ANSWER',
        prompt: '3 x 4?',
        answer: '12',
      },
    ],
  }
}

describe('spin-wheel engine', () => {
  it('exposes 8 wheel segments both with and without surprises', () => {
    expect(getWheelSegments(true)).toHaveLength(8)
    expect(getWheelSegments(false)).toHaveLength(8)
    expect(
      getWheelSegments(false).every(
        (s) => s.kind !== 'BONUS' && s.kind !== 'BOMB' && s.kind !== 'SWAP',
      ),
    ).toBe(true)
  })

  it('awards 2x points on QUESTION_2X, applies BONUS without consuming question, and restores via Undo', () => {
    const start = createSpinWheelSession(makePack(), {
      packId: 'pack-spin',
      packTitle: 'Paket IPA',
      teams: ['Tim A', 'Tim B'],
      questionLimit: null,
      shuffleQuestions: false,
      enableSurprises: true,
      basePoints: 100,
      timerSeconds: 30,
    })

    const onDouble = landOnSegment(start, 'QUESTION_2X')
    expect(onDouble.activeModal?.kind).toBe('QUESTION')
    const afterDouble = judgeSpinShort(onDouble, true)
    expect(afterDouble.teams[0]?.score).toBe(200)
    expect(afterDouble.nextQuestionIndex).toBe(1)
    expect(afterDouble.activeTeamIndex).toBe(1)

    const onBonus = landOnSegment(afterDouble, 'BONUS')
    const afterBonus = applySpinSurprise(onBonus)
    expect(afterBonus.teams[1]?.score).toBe(100)
    expect(afterBonus.nextQuestionIndex).toBe(1)
    expect(afterBonus.activeTeamIndex).toBe(0)

    const undone = undoSpinAction(afterBonus)
    expect(undone.teams[1]?.score).toBe(0)
    expect(undone.activeTeamIndex).toBe(1)
  })

  it('supports REBUTAN awarding points to any chosen team on both MC and short answer and finishes when deck empties', () => {
    const start = createSpinWheelSession(makePack(), {
      packId: 'pack-spin',
      packTitle: 'Paket IPA',
      teams: ['Tim A', 'Tim B', 'Tim C'],
      questionLimit: 2,
      shuffleQuestions: false,
      enableSurprises: true,
      basePoints: 100,
      timerSeconds: 0,
    })

    const q1 = landOnSegment(start, 'REBUTAN')
    const afterQ1 = judgeSpinShort(q1, true, start.teams[2]?.id)
    expect(afterQ1.teams[2]?.score).toBe(100)
    expect(afterQ1.teams[0]?.score).toBe(0)
    expect(afterQ1.nextQuestionIndex).toBe(1)

    const q2 = landOnSegment(afterQ1, 'REBUTAN')
    const selected = selectSpinChoice(q2, 'B')
    expect(selected.activeModal?.kind).toBe('QUESTION')
    if (selected.activeModal?.kind === 'QUESTION') {
      expect(selected.activeModal.rebutanWinnerPending).toBe(true)
    }
    const finished = awardRebutanWinner(selected, start.teams[1]?.id ?? '')
    expect(finished.teams[1]?.score).toBe(100)
    expect(finished.phase).toBe('FINISHED')

    const undoneFromPodium = undoSpinAction(finished)
    expect(undoneFromPodium.phase).toBe('PLAYING')
    expect(undoneFromPodium.nextQuestionIndex).toBe(1)
  })

  it('handles normal MC question resolve and close cleanly', () => {
    const start = createSpinWheelSession(makePack(), {
      packId: 'pack-spin',
      packTitle: 'Paket IPA',
      teams: ['Tim A', 'Tim B'],
      questionLimit: null,
      shuffleQuestions: false,
      enableSurprises: false,
      basePoints: 100,
      timerSeconds: 0,
    })
    const step1 = judgeSpinShort(landOnSegment(start, 'QUESTION_1X'), false)
    const mcOpen = landOnSegment(step1, 'QUESTION_3X')
    const mcResolved = selectSpinChoice(mcOpen, 'B')
    expect(mcResolved.teams[1]?.score).toBe(300)
    const mcClosed = closeResolvedSpinQuestion(mcResolved)
    expect(mcClosed.activeModal).toBeNull()
    expect(mcClosed.nextQuestionIndex).toBe(2)
  })
})
