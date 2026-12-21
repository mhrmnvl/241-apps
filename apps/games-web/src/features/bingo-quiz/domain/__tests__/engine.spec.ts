import { describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import {
  answerBingoChoice,
  closeBingoResolved,
  createBingoSession,
  findBingoLines,
  judgeBingoShort,
  openBingoCell,
  undoBingoAction,
} from '../engine'

function makePack(count = 12): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-bingo',
    title: 'Paket Bingo',
    subject: 'Matematika',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: Array.from({ length: count }, (_, i) =>
      i === 1
        ? {
            id: `q-${i}`,
            type: 'MULTIPLE_CHOICE' as const,
            prompt: `Soal ${i + 1}`,
            options: [
              { key: 'A' as const, text: 'Benar' },
              { key: 'B' as const, text: 'Salah' },
            ],
            correctKey: 'A' as const,
          }
        : {
            id: `q-${i}`,
            type: 'SHORT_ANSWER' as const,
            prompt: `Soal ${i + 1}`,
            answer: `Jawab ${i + 1}`,
          },
    ),
  }
}

describe('bingo-quiz engine', () => {
  it('claims cells, detects a 3x3 bingo line for +300 bonus & instant win in FIRST_LINE mode, and supports Undo', () => {
    const s0 = createBingoSession(makePack(12), {
      packId: 'p-bingo',
      packTitle: 'Paket Bingo',
      teams: ['Tim Biru', 'Tim Emas'],
      gridSize: 3,
      winMode: 'FIRST_LINE',
      shuffleQuestions: false,
      timerSeconds: 0,
    })

    expect(s0.cells).toHaveLength(9)
    const teamA = s0.teams[0]?.id ?? ''

    const s1 = judgeBingoShort(openBingoCell(s0, 0), true)
    expect(s1.cells[0]?.ownerTeamId).toBe(teamA)
    expect(s1.teams[0]?.score).toBe(100)

    const s2 = judgeBingoShort(openBingoCell(s1, 4), false)
    expect(s2.cells[4]?.ownerTeamId).toBeNull()
    expect(s2.cells[4]?.blocked).toBe(false)

    const s3Choice = answerBingoChoice(openBingoCell(s2, 1), 'A')
    expect(s3Choice.cells[1]?.ownerTeamId).toBe(teamA)
    const s3 = closeBingoResolved(s3Choice)

    const s4 = judgeBingoShort(openBingoCell(s3, 8), true)

    const s5 = judgeBingoShort(openBingoCell(s4, 2), true)
    expect(s5.phase).toBe('FINISHED')
    expect(s5.teams[0]?.score).toBe(600)
    expect(findBingoLines(s5.cells, 3, teamA)).toHaveLength(1)

    const undone = undoBingoAction(s5)
    expect(undone.phase).toBe('PLAYING')
    expect(undone.cells[2]?.ownerTeamId).toBeNull()
  })

  it('fills 4x4 grid cleanly even when pack has 12 questions', () => {
    const s = createBingoSession(makePack(12), {
      packId: 'p-bingo',
      packTitle: 'Paket Bingo',
      teams: ['Tim Biru', 'Tim Emas'],
      gridSize: 4,
      winMode: 'MOST_LINES',
      shuffleQuestions: false,
      timerSeconds: 0,
    })
    expect(s.cells).toHaveLength(16)
  })
})
