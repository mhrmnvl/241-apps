import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  awardRocketRebutan,
  closeRocketResolved,
  createRocketRaceSession,
  judgeRocketShort,
  selectRocketChoice,
  undoRocketAction,
} from '../engine'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-race',
    title: 'Paket Balap',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      { id: 'q1', type: 'SHORT_ANSWER', prompt: '1 + 1?', answer: '2' },
      { id: 'q2', type: 'SHORT_ANSWER', prompt: '2 + 2?', answer: '4' },
      {
        id: 'q3',
        type: 'MULTIPLE_CHOICE',
        prompt: '3 + 3?',
        options: [
          { key: 'A', text: '5' },
          { key: 'B', text: '6' },
        ],
        correctKey: 'B',
      },
      { id: 'q4', type: 'SHORT_ANSWER', prompt: '4 + 4?', answer: '8' },
    ],
  }
}

describe('rocket-race engine', () => {
  it('advances rocket +1 step, triggers +2 turbo boost on 2-streak, finishes at targetSteps, and restores via Undo', () => {
    const init = createRocketRaceSession(makePack(), {
      packId: 'p-race',
      packTitle: 'Paket Balap',
      teams: ['Tim A', 'Tim B'],
      mode: 'TURN',
      targetSteps: 3,
      turboStreak: true,
      shuffleQuestions: false,
      timerSeconds: 0,
    })

    const s1 = judgeRocketShort(init, true)
    expect(s1.teams[0]?.steps).toBe(1)
    expect(s1.teams[0]?.streak).toBe(1)
    expect(s1.activeTeamIndex).toBe(1)

    const s2 = judgeRocketShort(s1, false)
    expect(s2.teams[1]?.steps).toBe(0)
    expect(s2.activeTeamIndex).toBe(0)

    const s3Choice = selectRocketChoice(s2, 'B')
    expect(s3Choice.teams[0]?.steps).toBe(3)
    expect(s3Choice.teams[0]?.streak).toBe(2)

    const finished = closeRocketResolved(s3Choice)
    expect(finished.phase).toBe('FINISHED')

    const undone = undoRocketAction(finished)
    expect(undone.phase).toBe('PLAYING')
    expect(undone.teams[0]?.steps).toBe(1)
  })

  it('supports REBUTAN mode awarding steps to any chosen team', () => {
    const init = createRocketRaceSession(makePack(), {
      packId: 'p-race',
      packTitle: 'Paket Balap',
      teams: ['Tim A', 'Tim B', 'Tim C'],
      mode: 'REBUTAN',
      targetSteps: 5,
      turboStreak: false,
      shuffleQuestions: false,
      timerSeconds: 0,
    })

    const s1 = judgeRocketShort(init, true, init.teams[2]?.id)
    expect(s1.teams[2]?.steps).toBe(1)
    expect(s1.teams[0]?.steps).toBe(0)

    const s2 = judgeRocketShort(s1, false)
    const s3 = selectRocketChoice(s2, 'B')
    expect(s3.rebutanWinnerPending).toBe(true)
    const s4 = awardRocketRebutan(s3, init.teams[1]?.id ?? null)
    expect(s4.teams[1]?.steps).toBe(1)
  })
})
