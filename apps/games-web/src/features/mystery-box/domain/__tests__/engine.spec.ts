import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  MAX_UNDO_HISTORY,
  adjustTeamScore,
  answerMultipleChoice,
  applySurprise,
  cancelOpenBox,
  closeResolvedModal,
  createMysteryBoxSession,
  getTeamRankings,
  judgeShortAnswer,
  openBox,
  revealShortAnswer,
  undoLastAction,
} from '../engine'
import type {
  MysteryBoxConfig,
  MysteryBoxSession,
  SurpriseKind,
} from '../types'

function makeTestPack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'pack-1',
    title: 'Tes',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-09T00:00:00.000Z',
    updatedAt: '2026-12-09T00:00:00.000Z',
    questions: [
      {
        id: 'q1',
        type: 'SHORT_ANSWER',
        prompt: '2 + 2?',
        answer: '4',
      },
      {
        id: 'q2',
        type: 'MULTIPLE_CHOICE',
        prompt: 'Ibu kota RI?',
        options: [
          { key: 'A', text: 'Bandung' },
          { key: 'B', text: 'Jakarta' },
        ],
        correctKey: 'B',
        points: 150,
      },
    ],
  }
}

function makeConfig(
  overrides: Partial<MysteryBoxConfig> = {},
): MysteryBoxConfig {
  return {
    packId: 'pack-1',
    packTitle: 'Tes',
    teams: ['Tim A', 'Tim B'],
    questionLimit: null,
    shuffleBoxes: false,
    enableSurprises: false,
    basePoints: 100,
    timerSeconds: 0,
    ...overrides,
  }
}

function makeSessionWithSurprise(
  surpriseKind: SurpriseKind,
  scores: number[],
): MysteryBoxSession {
  const base = createMysteryBoxSession(
    makeTestPack(),
    makeConfig({ teams: scores.map((_, idx) => `Tim ${idx + 1}`) }),
  )
  return {
    ...base,
    teams: base.teams.map((t, idx) => ({ ...t, score: scores[idx] ?? 0 })),
    boxes: [
      {
        number: 1,
        kind: 'SURPRISE',
        surpriseKind,
        status: 'CLOSED',
      },
      ...base.boxes.slice(1),
    ],
  }
}

describe('mystery-box engine', () => {
  it('cancelOpenBox closes modal without resolving box, changing score, or advancing turn', () => {
    const s0 = createMysteryBoxSession(makeTestPack(), makeConfig())
    const s1 = openBox(s0, 1)
    expect(s1.activeModal?.boxNumber).toBe(1)
    const s2 = cancelOpenBox(s1)
    expect(s2.activeModal).toBeNull()
    expect(s2.boxes[0]?.status).toBe('CLOSED')
    expect(s2.activeTeamIndex).toBe(0)
    expect(s2.undoStack).toHaveLength(0)
  })

  it('scores SHORT_ANSWER and MULTIPLE_CHOICE, advances turn, and restores exact state on Undo', () => {
    const s0 = createMysteryBoxSession(makeTestPack(), makeConfig())
    const s1 = judgeShortAnswer(revealShortAnswer(openBox(s0, 1)), true)
    expect(s1.teams[0]?.score).toBe(100)
    expect(s1.boxes[0]?.status).toBe('RESOLVED')
    expect(s1.activeTeamIndex).toBe(1)

    const s2 = answerMultipleChoice(openBox(s1, 2), 'B')
    expect(s2.teams[1]?.score).toBe(150)
    expect(s2.activeModal?.kind).toBe('QUESTION')
    const s3 = closeResolvedModal(s2)
    expect(s3.phase).toBe('FINISHED')

    const undone = undoLastAction(s1)
    expect(undone.teams[0]?.score).toBe(0)
    expect(undone.boxes[0]?.status).toBe('CLOSED')
    expect(undone.activeTeamIndex).toBe(0)
  })

  it('clamps score at 0 on BOMB or negative adjustment and Undo restores pre-clamped score', () => {
    const s0 = createMysteryBoxSession(makeTestPack(), makeConfig())
    const team0 = s0.teams[0]
    expect(team0).toBeDefined()
    if (!team0) return
    const s1 = adjustTeamScore(s0, team0.id, 20)
    const s2 = adjustTeamScore(s1, team0.id, -50)
    expect(s2.teams[0]?.score).toBe(0)
    const restored = undoLastAction(s2)
    expect(restored.teams[0]?.score).toBe(20)

    const bombSession = makeSessionWithSurprise('BOMB', [30, 100])
    const afterBomb = applySurprise(openBox(bombSession, 1))
    expect(afterBomb.teams[0]?.score).toBe(0)
    expect(undoLastAction(afterBomb).teams[0]?.score).toBe(30)

    const noopAtZero = adjustTeamScore(s0, team0.id, -50)
    expect(noopAtZero.teams[0]?.score).toBe(0)
    expect(noopAtZero.undoStack).toHaveLength(0)
  })

  it('handles SWAP surprise for 3 teams and restores both scores on Undo', () => {
    const session = makeSessionWithSurprise('SWAP', [300, 100, 50])
    const target = session.teams[2]
    expect(target).toBeDefined()
    if (!target) return
    const opened = openBox(session, 1)
    const swapped = applySurprise(opened, target.id)
    expect(swapped.teams.map((t) => t.score)).toEqual([50, 100, 300])
    expect(swapped.activeTeamIndex).toBe(1)
    const undone = undoLastAction(swapped)
    expect(undone.teams.map((t) => t.score)).toEqual([300, 100, 50])
    expect(undone.boxes[0]?.status).toBe('CLOSED')
  })

  it('caps undo stack at 30 snapshots and ranks tied teams accurately', () => {
    let s = createMysteryBoxSession(makeTestPack(), makeConfig())
    const team0 = s.teams[0]
    expect(team0).toBeDefined()
    if (!team0) return
    for (let i = 0; i < 35; i += 1) s = adjustTeamScore(s, team0.id, 10)
    expect(s.undoStack).toHaveLength(MAX_UNDO_HISTORY)

    const rankings = getTeamRankings([
      { id: '1', name: 'A', score: 200, colorIndex: 0 },
      { id: '2', name: 'B', score: 200, colorIndex: 1 },
      { id: '3', name: 'C', score: 100, colorIndex: 2 },
    ])
    expect(rankings.map((r) => [r.team.name, r.rank, r.isTied])).toEqual([
      ['A', 1, true],
      ['B', 1, true],
      ['C', 3, false],
    ])
  })

  it('does not duplicate question imageDataUrl payloads across undoStack snapshots', () => {
    const bigImage = `data:image/png;base64,${'A'.repeat(20_000)}`
    const pack = makeTestPack()
    if (pack.questions[0]) pack.questions[0].imageDataUrl = bigImage
    let s = createMysteryBoxSession(pack, makeConfig())
    const team0 = s.teams[0]
    expect(team0).toBeDefined()
    if (!team0) return
    for (let i = 0; i < 10; i += 1) s = adjustTeamScore(s, team0.id, 10)
    const serializedBytes = JSON.stringify(s).length
    expect(serializedBytes).toBeLessThan(bigImage.length * 2)

    const opened = judgeShortAnswer(revealShortAnswer(openBox(s, 1)), true)
    const reverted = undoLastAction(opened)
    expect(reverted.boxes[0]?.status).toBe('CLOSED')
    if (reverted.boxes[0]?.kind === 'QUESTION') {
      expect(reverted.boxes[0].question.imageDataUrl).toBe(bigImage)
    }
  })
})
