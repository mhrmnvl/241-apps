// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createJeopardySession } from '../../domain/engine'
import { saveJeopardySession } from '../../domain/session-storage'
import JeopardyBoardView from '../JeopardyBoardView.vue'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-j',
    title: 'IPA',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      { id: 'q1', type: 'SHORT_ANSWER', prompt: 'Air = ?', answer: 'H2O' },
      { id: 'q2', type: 'SHORT_ANSWER', prompt: 'Garam = ?', answer: 'NaCl' },
    ],
  }
}

describe('JeopardyBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('opens a point cell, scores it, finishes board, and restores via Undo', async () => {
    const session = createJeopardySession(
      [makePack()],
      {
        packIds: ['p-j'],
        title: 'IPA',
        teams: ['Tim A', 'Tim B'],
        rowsPerColumn: 2,
        enableDailyDouble: false,
        shuffleQuestions: false,
        timerSeconds: 0,
      },
      () => 0,
    )
    saveJeopardySession(session, window.sessionStorage)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/main/papan-poin', component: { template: '<div />' } },
        { path: '/main/papan-poin/papan', component: JeopardyBoardView },
      ],
    })
    await router.push('/main/papan-poin/papan')
    await router.isReady()

    const wrapper = mount(JeopardyBoardView, { global: { plugins: [router] } })
    await wrapper.get('[data-testid="jeopardy-c0-r0"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="question-modal"]').exists()).toBe(true)

    await wrapper.get('[data-testid="judge-correct-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.get('[data-testid="team-score-0"]').text()).toContain('100')

    await wrapper.get('[data-testid="jeopardy-c0-r1"]').trigger('click')
    await wrapper.get('[data-testid="judge-correct-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)

    await wrapper.get('[data-testid="podium-undo-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(false)
    wrapper.unmount()
  })
})
