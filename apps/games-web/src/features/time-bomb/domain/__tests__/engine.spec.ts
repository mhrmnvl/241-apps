import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  answerTimeBombChoice,
  createTimeBombSession,
  judgeTimeBombShort,
  proceedAfterExplosion,
  startBombRound,
  triggerBombExplosion,
  undoTimeBombAction,
} from '../engine'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-bomb',
    title: 'Paket Cepat',
    subject: 'Matematika',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      { id: 'q1', type: 'SHORT_ANSWER', prompt: '5 + 5?', answer: '10' },
      {
        id: 'q2',
        type: 'MULTIPLE_CHOICE',
        prompt: '6 x 7?',
        options: [
          { key: 'A', text: '40' },
          { key: 'B', text: '42' },
        ],
        correctKey: 'B',
      },
      { id: 'q3', type: 'SHORT_ANSWER', prompt: '9 - 4?', answer: '5' },
    ],
  }
}

describe('time-bomb engine', () => {
  it('passes bomb on correct answer, keeps bomb on wrong answer, deducts penalty on explosion, and restores on Undo', () => {
    const init = createTimeBombSession(makePack(), {
      packId: 'p-bomb',
      packTitle: 'Paket Cepat',
      teams: ['Tim A', 'Tim B'],
      totalRounds: 2,
      fuseSeconds: 60,
      secretFuse: false,
      shuffleQuestions: false,
      basePoints: 100,
      bombPenalty: 50,
    })
    expect(init.phase).toBe('READY')

    const ticking = startBombRound(init)
    expect(ticking.phase).toBe('TICKING')

    const afterRight = judgeTimeBombShort(ticking, true)
    expect(afterRight.teams[0]?.score).toBe(100)
    expect(afterRight.activeTeamIndex).toBe(1)
    expect(afterRight.currentQuestionIndex).toBe(1)

    const afterWrongMc = answerTimeBombChoice(afterRight, 'A')
    expect(afterWrongMc.teams[1]?.score).toBe(0)
    expect(afterWrongMc.activeTeamIndex).toBe(1)
    expect(afterWrongMc.currentQuestionIndex).toBe(2)

    const exploded = triggerBombExplosion(afterWrongMc)
    expect(exploded.phase).toBe('EXPLODED')
    expect(exploded.explodedTeamIndex).toBe(1)
    expect(exploded.teams[1]?.score).toBe(0)

    const nextRound = proceedAfterExplosion(exploded)
    expect(nextRound.phase).toBe('READY')
    expect(nextRound.currentRound).toBe(2)
    expect(nextRound.activeTeamIndex).toBe(0)

    const undone = undoTimeBombAction(exploded)
    expect(undone.phase).toBe('TICKING')
    expect(undone.activeTeamIndex).toBe(1)
  })

  it('finishes game when final round explodes or question deck runs out', () => {
    const init = createTimeBombSession(makePack(), {
      packId: 'p-bomb',
      packTitle: 'Paket Cepat',
      teams: ['Tim A', 'Tim B'],
      totalRounds: 1,
      fuseSeconds: 45,
      secretFuse: true,
      shuffleQuestions: false,
      basePoints: 100,
      bombPenalty: 50,
    })
    const ticking = startBombRound(init)
    const afterQ1 = judgeTimeBombShort(ticking, true)
    const exploded = triggerBombExplosion(afterQ1)
    expect(exploded.teams[1]?.score).toBe(0)
    const done = proceedAfterExplosion(exploded)
    expect(done.phase).toBe('FINISHED')
  })
})
