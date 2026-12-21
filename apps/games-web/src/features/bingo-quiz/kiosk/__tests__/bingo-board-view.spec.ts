// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createBingoSession } from '../../domain/engine'
import { saveBingoSession } from '../../domain/session-storage'
import BingoBoardView from '../BingoBoardView.vue'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-b',
    title: 'Demo Bingo',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: Array.from({ length: 9 }, (_, i) => ({
      id: `q-${i}`,
      type: 'SHORT_ANSWER' as const,
      prompt: `Soal ${i + 1}`,
      answer: `Jawab ${i + 1}`,
    })),
  }
}

describe('BingoBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('claims cells on correct answers and completes a 3x3 bingo line to show podium', async () => {
    const session = createBingoSession(makePack(), {
      packId: 'p-b',
      packTitle: 'Demo Bingo',
      teams: ['Tim Biru', 'Tim Hijau'],
      gridSize: 3,
      winMode: 'FIRST_LINE',
      shuffleQuestions: false,
      timerSeconds: 0,
    })
    saveBingoSession(session, window.sessionStorage)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/main/bingo-strategi', component: { template: '<div />' } },
        { path: '/main/bingo-strategi/papan', component: BingoBoardView },
      ],
    })
    await router.push('/main/bingo-strategi/papan')
    await router.isReady()

    const wrapper = mount(BingoBoardView, { global: { plugins: [router] } })

    for (const [cellIdx, correct] of [
      [0, true],
      [3, true],
      [1, true],
      [4, true],
      [2, true],
    ] as const) {
      await wrapper
        .get(`[data-testid="bingo-cell-${cellIdx}"]`)
        .trigger('click')
      await nextTick()
      await wrapper
        .get(
          correct
            ? '[data-testid="judge-correct-btn"]'
            : '[data-testid="judge-wrong-btn"]',
        )
        .trigger('click')
      await nextTick()
    }

    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)
    expect(wrapper.get('[data-testid="team-score-0"]').text()).toContain('600')
    wrapper.unmount()
  })
})
