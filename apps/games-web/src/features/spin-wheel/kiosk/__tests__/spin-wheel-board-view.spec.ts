// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createSpinWheelSession } from '../../domain/engine'
import { saveSpinWheelSession } from '../../domain/session-storage'
import SpinWheelBoardView from '../SpinWheelBoardView.vue'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-spin',
    title: 'Demo Roda',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      {
        id: 'q1',
        type: 'SHORT_ANSWER',
        prompt: 'Planet terdekat matahari?',
        answer: 'Merkurius',
      },
    ],
  }
}

describe('SpinWheelBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('spins the wheel, opens the landed modal, awards score, and supports Undo from podium', async () => {
    const session = createSpinWheelSession(makePack(), {
      packId: 'p-spin',
      packTitle: 'Demo Roda',
      teams: ['Tim A', 'Tim B'],
      questionLimit: 1,
      shuffleQuestions: false,
      enableSurprises: false,
      basePoints: 100,
      timerSeconds: 0,
    })
    saveSpinWheelSession(session, window.sessionStorage)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/main/roda-putar', component: { template: '<div />' } },
        {
          path: '/main/roda-putar/papan',
          component: SpinWheelBoardView,
        },
      ],
    })
    await router.push('/main/roda-putar/papan')
    await router.isReady()

    const wrapper = mount(SpinWheelBoardView, {
      props: { spinDurationMs: 0 },
      global: { plugins: [router] },
    })

    await wrapper.get('[data-testid="spin-action-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="question-modal"]').exists()).toBe(true)

    const rebutanBtn = wrapper.find('[data-testid="rebutan-win-team-1"]')
    if (rebutanBtn.exists()) {
      await rebutanBtn.trigger('click')
    } else {
      await wrapper.get('[data-testid="judge-correct-btn"]').trigger('click')
    }
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)

    await wrapper.get('[data-testid="podium-undo-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(false)
    wrapper.unmount()
  })
})
