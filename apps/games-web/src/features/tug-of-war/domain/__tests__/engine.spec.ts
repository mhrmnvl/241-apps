import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  awardTugPull,
  closeTugResolved,
  createTugOfWarSession,
  getTugRankings,
  judgeTugTurnShort,
  selectTugChoice,
  undoTugAction,
} from '../engine'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-tug',
    title: 'Paket Tambang',
    subject: 'IPS',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      { id: 'q1', type: 'SHORT_ANSWER', prompt: 'Soal 1', answer: 'A' },
      {
        id: 'q2',
        type: 'MULTIPLE_CHOICE',
        prompt: 'Soal 2',
        options: [
          { key: 'A', text: 'Benar' },
          { key: 'B', text: 'Salah' },
        ],
        correctKey: 'A',
      },
      { id: 'q3', type: 'SHORT_ANSWER', prompt: 'Soal 3', answer: 'C' },
    ],
  }
}

describe('tug-of-war engine', () => {
  it('pulls rope left/right in REBUTAN mode, finishes at ±targetPulls, ranks winner #1, and restores via Undo', () => {
    const init = createTugOfWarSession(makePack(), {
      packId: 'p-tug',
      packTitle: 'Paket Tambang',
      leftTeamName: 'Kubu Kiri',
      rightTeamName: 'Kubu Kanan',
      mode: 'REBUTAN',
      targetPulls: 2,
      shuffleQuestions: false,
      timerSeconds: 0,
    })

    const p1 = awardTugPull(init, 'LEFT')
    expect(p1.ropePosition).toBe(-1)
    expect(p1.phase).toBe('PLAYING')

    const mcPicked = selectTugChoice(p1, 'A')
    expect(mcPicked.rebutanPullPending).toBe(true)

    const p2 = awardTugPull(mcPicked, 'LEFT')
    expect(p2.ropePosition).toBe(-2)
    expect(p2.phase).toBe('FINISHED')

    const rankings = getTugRankings(p2)
    expect(rankings[0]?.team.name).toBe('Kubu Kiri')
    expect(rankings[0]?.rank).toBe(1)

    const undone = undoTugAction(p2)
    expect(undone.phase).toBe('PLAYING')
    expect(undone.ropePosition).toBe(-1)
  })

  it('alternates turns and resolves MC cleanly in TURN mode', () => {
    const init = createTugOfWarSession(makePack(), {
      packId: 'p-tug',
      packTitle: 'Paket Tambang',
      leftTeamName: 'Kubu Kiri',
      rightTeamName: 'Kubu Kanan',
      mode: 'TURN',
      targetPulls: 4,
      shuffleQuestions: false,
      timerSeconds: 0,
    })

    const s1 = judgeTugTurnShort(init, false)
    expect(s1.ropePosition).toBe(0)
    expect(s1.activeSide).toBe('RIGHT')

    const s2 = selectTugChoice(s1, 'A')
    expect(s2.ropePosition).toBe(1)
    const s3 = closeTugResolved(s2)
    expect(s3.activeSide).toBe('LEFT')
  })
})
