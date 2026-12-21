import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  answerJeopardyChoice,
  closeJeopardyResolved,
  createJeopardySession,
  judgeJeopardyShort,
  openJeopardyCell,
  undoJeopardyAction,
} from '../engine'

function makePack(id: string, title: string): QuestionPack {
  return {
    schemaVersion: 1,
    id,
    title,
    subject: title,
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      {
        id: `${id}-q1`,
        type: 'SHORT_ANSWER',
        prompt: `${title} 1`,
        answer: 'A',
      },
      {
        id: `${id}-q2`,
        type: 'MULTIPLE_CHOICE',
        prompt: `${title} 2`,
        options: [
          { key: 'A', text: 'Salah' },
          { key: 'B', text: 'Benar' },
        ],
        correctKey: 'B',
      },
      {
        id: `${id}-q3`,
        type: 'SHORT_ANSWER',
        prompt: `${title} 3`,
        answer: 'C',
      },
      {
        id: `${id}-q4`,
        type: 'SHORT_ANSWER',
        prompt: `${title} 4`,
        answer: 'D',
      },
    ],
  }
}

describe('jeopardy engine', () => {
  it('builds category columns from multiple packs with escalating 100-400 tiers and awards exact points', () => {
    const p1 = makePack('ipa', 'IPA')
    const p2 = makePack('ips', 'IPS')
    const session = createJeopardySession(
      [p1, p2],
      {
        packIds: ['ipa', 'ips'],
        title: 'IPA + IPS',
        teams: ['Tim A', 'Tim B'],
        rowsPerColumn: 2,
        enableDailyDouble: false,
        shuffleQuestions: false,
        timerSeconds: 0,
      },
      () => 0,
    )

    expect(session.columns).toHaveLength(2)
    expect(session.columns[0]?.title).toBe('IPA')
    expect(session.columns[0]?.cells.map((c) => c.points)).toEqual([100, 200])

    const opened1 = openJeopardyCell(session, 'c0-r0')
    const judged1 = judgeJeopardyShort(opened1, true)
    expect(judged1.teams[0]?.score).toBe(100)
    expect(judged1.activeTeamIndex).toBe(1)

    const opened2 = openJeopardyCell(judged1, 'c0-r1')
    const answered2 = answerJeopardyChoice(opened2, 'B')
    expect(answered2.teams[1]?.score).toBe(200)
    const closed2 = closeJeopardyResolved(answered2)
    expect(closed2.activeModal).toBeNull()

    const undone = undoJeopardyAction(closed2)
    expect(undone.teams[1]?.score).toBe(0)
    expect(undone.columns[0]?.cells[1]?.status).toBe('CLOSED')
  })

  it('auto-splits a single pack into multiple columns and doubles points on Daily Double cells', () => {
    const p1 = makePack('ipa', 'IPA')
    const session = createJeopardySession(
      [p1],
      {
        packIds: ['ipa'],
        title: 'IPA',
        teams: ['Tim A', 'Tim B'],
        rowsPerColumn: 2,
        enableDailyDouble: true,
        shuffleQuestions: false,
        timerSeconds: 0,
      },
      () => 0,
    )

    expect(session.columns).toHaveLength(2)
    const ddCell = session.columns
      .flatMap((c) => c.cells)
      .find((c) => c.isDailyDouble)
    expect(ddCell).toBeDefined()
    if (!ddCell) return

    const opened = openJeopardyCell(session, ddCell.id)
    const after = judgeJeopardyShort(opened, true)
    expect(after.teams[0]?.score).toBe(ddCell.points * 2)
  })
})
