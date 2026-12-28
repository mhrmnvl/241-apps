// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createTimeBombSession } from '../../domain/engine'
import { saveTimeBombSession } from '../../domain/session-storage'
import TimeBombBoardView from '../TimeBombBoardView.vue'

function makePack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p-bomb',
    title: 'Demo Bom',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-10T00:00:00.000Z',
    updatedAt: '2026-12-10T00:00:00.000Z',
    questions: [
      {
        id: 'q1',
        type: 'SHORT_ANSWER',
        prompt: 'Air membeku di?',
        answer: '0C',
      },
      {
        id: 'q2',
        type: 'SHORT_ANSWER',
        prompt: 'Ibukota Jawa Barat?',
        answer: 'Bandung',
      },
    ],
  }
}

describe('TimeBombBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('starts round, passes bomb on correct answer, triggers explosion on fuse timeout, and reaches podium', async () => {
    vi.useFakeTimers()
    const session = createTimeBombSession(makePack(), {
      packId: 'p-bomb',
      packTitle: 'Demo Bom',
      teams: ['Tim A', 'Tim B'],
      totalRounds: 1,
      fuseSeconds: 45,
      secretFuse: false,
      shuffleQuestions: false,
      basePoints: 100,
      bombPenalty: 50,
    })
    saveTimeBombSession(session, window.sessionStorage)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: { template: '<div />' } },
        { path: '/main/bom-waktu', component: { template: '<div />' } },
        { path: '/main/bom-waktu/papan', component: TimeBombBoardView },
      ],
    })
    await router.push('/main/bom-waktu/papan')
    await router.isReady()

    const wrapper = mount(TimeBombBoardView, {
      global: { plugins: [router] },
      attachTo: document.body,
    })
    const expectOnlyDialog = (name: string) => {
      const dialog = wrapper.get('[role=dialog]')
      expect(dialog.attributes('aria-modal')).toBe('true')
      expect(dialog.attributes('aria-label')).toBe(name)
      expect(document.activeElement).toBe(dialog.element)
      expect(
        [...wrapper.element.children].filter(
          (part) => !part.hasAttribute('inert'),
        ),
      ).toEqual([dialog.element])
    }

    await wrapper.get('[data-testid="start-bomb-round-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="bomb-question-panel"]').exists()).toBe(
      true,
    )

    await wrapper.get('[data-testid="bomb-correct-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.get('[data-testid="team-score-0"]').text()).toContain('100')

    vi.advanceTimersByTime(45_000)
    await nextTick()
    expect(
      wrapper.find('[data-testid="bomb-explosion-overlay"]').exists(),
    ).toBe(true)
    expectOnlyDialog('Waktu Habis!')

    await wrapper.get('[data-testid="bomb-next-round-btn"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)
    expectOnlyDialog('Permainan Selesai!')

    wrapper.unmount()
    vi.useRealTimers()
  })
})
