// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createTugOfWarSession } from '../../domain/engine'
import { saveTugOfWarSession } from '../../domain/session-storage'
import TugOfWarBoardView from '../TugOfWarBoardView.vue'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-tug',
    title: 'Demo Tambang',
    subject: 'IPS',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      { id: 'q1', type: 'SHORT_ANSWER', prompt: 'Soal 1', answer: 'A' },
      { id: 'q2', type: 'SHORT_ANSWER', prompt: 'Soal 2', answer: 'B' },
    ],
  }
}

describe('TugOfWarBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('pulls rope to win in REBUTAN mode and supports Undo from podium', async () => {
    const session = createTugOfWarSession(makePack(), {
      packId: 'p-tug',
      packTitle: 'Demo Tambang',
      leftTeamName: 'Kubu Kiri',
      rightTeamName: 'Kubu Kanan',
      mode: 'REBUTAN',
      targetPulls: 1,
      shuffleQuestions: false,
      timerSeconds: 0,
    })
    saveTugOfWarSession(session, window.sessionStorage)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/main/tarik-tambang', component: { template: '<div />' } },
        { path: '/main/tarik-tambang/papan', component: TugOfWarBoardView },
      ],
    })
    await router.push('/main/tarik-tambang/papan')
    await router.isReady()

    const wrapper = mount(TugOfWarBoardView, { global: { plugins: [router] } })
    await wrapper.get('[data-testid="tug-pull-right-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)

    await wrapper.get('[data-testid="podium-undo-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(false)
    expect(wrapper.get('[data-testid="tug-status-label"]').text()).toContain(
      'Seimbang',
    )
    wrapper.unmount()
  })
})
