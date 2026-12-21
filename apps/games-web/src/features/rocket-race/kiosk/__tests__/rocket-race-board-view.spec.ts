// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createRocketRaceSession } from '../../domain/engine'
import { saveRocketRaceSession } from '../../domain/session-storage'
import RocketRaceBoardView from '../RocketRaceBoardView.vue'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-r',
    title: 'Demo Balap',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      {
        id: 'q1',
        type: 'SHORT_ANSWER',
        prompt: 'Ibukota RI?',
        answer: 'Jakarta',
      },
      { id: 'q2', type: 'SHORT_ANSWER', prompt: '2 + 3?', answer: '5' },
    ],
  }
}

describe('RocketRaceBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('advances rocket on correct answer, finishes at targetSteps, and restores on Undo', async () => {
    const session = createRocketRaceSession(makePack(), {
      packId: 'p-r',
      packTitle: 'Demo Balap',
      teams: ['Roket A', 'Roket B'],
      mode: 'TURN',
      targetSteps: 1,
      turboStreak: true,
      shuffleQuestions: false,
      timerSeconds: 0,
    })
    saveRocketRaceSession(session, window.sessionStorage)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/main/balap-roket', component: { template: '<div />' } },
        { path: '/main/balap-roket/papan', component: RocketRaceBoardView },
      ],
    })
    await router.push('/main/balap-roket/papan')
    await router.isReady()

    const wrapper = mount(RocketRaceBoardView, {
      global: { plugins: [router] },
    })
    await wrapper.get('[data-testid="rocket-correct-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.get('[data-testid="rocket-steps-0"]').text()).toContain(
      '1/1',
    )
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)

    await wrapper.get('[data-testid="podium-undo-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(false)
    expect(wrapper.get('[data-testid="rocket-steps-0"]').text()).toContain(
      '0/1',
    )
    wrapper.unmount()
  })
})
