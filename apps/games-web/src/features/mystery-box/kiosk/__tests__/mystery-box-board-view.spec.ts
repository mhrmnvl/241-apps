// @vitest-environment happy-dom
import { nextTick } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import type { VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { QuestionPack } from '@/features/question-bank/domain/types'
import { createMysteryBoxSession } from '../../domain/engine'
import { saveMysteryBoxSession } from '../../domain/session-storage'
import MysteryBoxBoardView from '../MysteryBoxBoardView.vue'

function makeDeterministicPack(): QuestionPack {
  return {
    schemaVersion: 1,
    id: 'p1',
    title: 'Demo',
    subject: 'IPA',
    description: '',
    createdAt: '2026-12-09T00:00:00.000Z',
    updatedAt: '2026-12-09T00:00:00.000Z',
    questions: [
      {
        id: 'q1',
        type: 'SHORT_ANSWER',
        prompt: 'Ibukota RI?',
        answer: 'Jakarta',
      },
      {
        id: 'q2',
        type: 'MULTIPLE_CHOICE',
        prompt: '2 + 2?',
        options: [
          { key: 'A', text: '3' },
          { key: 'B', text: '4' },
        ],
        correctKey: 'B',
      },
    ],
  }
}

async function mountBoardView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: { template: '<div />' } },
      { path: '/main/kotak-bernomor', component: { template: '<div />' } },
      { path: '/main/kotak-bernomor/papan', component: MysteryBoxBoardView },
    ],
  })
  await router.push('/main/kotak-bernomor/papan')
  await router.isReady()
  return mount(MysteryBoxBoardView, {
    global: { plugins: [router] },
    attachTo: document.body,
  })
}

function reachable(wrapper: VueWrapper): Element[] {
  return [...wrapper.element.children].filter(
    (part) => !part.hasAttribute('inert'),
  )
}

describe('MysteryBoxBoardView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
    window.localStorage.clear()
  })

  it('opens a box, shows Waktu Habis without auto-closing on timeout, scores answer, and restores exact state on Undo', async () => {
    vi.useFakeTimers()
    const session = createMysteryBoxSession(makeDeterministicPack(), {
      packId: 'p1',
      packTitle: 'Demo',
      teams: ['Tim A', 'Tim B'],
      questionLimit: 2,
      shuffleBoxes: false,
      enableSurprises: false,
      basePoints: 100,
      timerSeconds: 15,
    })
    saveMysteryBoxSession(session, window.sessionStorage)
    const wrapper = await mountBoardView()

    await wrapper.get('[data-testid="box-1"]').trigger('click')
    expect(wrapper.find('[data-testid="question-modal"]').exists()).toBe(true)

    vi.advanceTimersByTime(15_000)
    await nextTick()
    expect(wrapper.find('[data-testid="question-modal"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('Waktu Habis')

    await wrapper.get('[data-testid="reveal-answer-btn"]').trigger('click')
    await wrapper.get('[data-testid="judge-correct-btn"]').trigger('click')
    expect(wrapper.get('[data-testid="team-score-0"]').text()).toContain('100')

    await wrapper.get('[data-testid="undo-btn"]').trigger('click')
    expect(wrapper.get('[data-testid="team-score-0"]').text()).toContain('0')
    expect(
      wrapper.get('[data-testid="box-1"]').attributes('disabled'),
    ).toBeUndefined()
    wrapper.unmount()
    vi.useRealTimers()
  })

  it.each([
    ['question', false, 'Kotak #1'],
    ['surprise card', true, 'Kotak #1 · Kartu Kejutan'],
  ])(
    'announces the %s of a box as a dialog and moves the focus there',
    async (_, enableSurprises, name) => {
      const session = createMysteryBoxSession(makeDeterministicPack(), {
        packId: 'p1',
        packTitle: 'Demo',
        teams: ['Tim A', 'Tim B'],
        questionLimit: 2,
        shuffleBoxes: false,
        enableSurprises: false,
        basePoints: 100,
        timerSeconds: 0,
      })
      const boxes = session.boxes.map((box) =>
        enableSurprises && box.number === 1
          ? {
              number: 1,
              kind: 'SURPRISE' as const,
              surpriseKind: 'BONUS' as const,
              status: 'CLOSED' as const,
            }
          : box,
      )
      saveMysteryBoxSession({ ...session, boxes }, window.sessionStorage)
      const wrapper = await mountBoardView()

      const box = wrapper.get<HTMLElement>('[data-testid="box-1"]')
      box.element.focus()
      await box.trigger('click')

      const dialog = wrapper.get('[role=dialog]')
      expect(dialog.attributes('aria-modal')).toBe('true')
      expect(dialog.attributes('aria-label')).toBe(name)
      expect(document.activeElement).toBe(dialog.element)
      expect(reachable(wrapper)).toEqual([dialog.element])

      const cancel = dialog
        .findAll('button')
        .find((button) => button.text().includes('Batal'))
      await cancel!.trigger('click')
      expect(reachable(wrapper)).toHaveLength(3)
      expect(document.activeElement).toBe(box.element)
      wrapper.unmount()
    },
  )

  it('handles fullscreen API rejection gracefully without crashing', async () => {
    const session = createMysteryBoxSession(makeDeterministicPack(), {
      packId: 'p1',
      packTitle: 'Demo',
      teams: ['Tim A', 'Tim B'],
      questionLimit: 2,
      shuffleBoxes: false,
      enableSurprises: false,
      basePoints: 100,
      timerSeconds: 0,
    })
    saveMysteryBoxSession(session, window.sessionStorage)
    Object.defineProperty(document.documentElement, 'requestFullscreen', {
      configurable: true,
      value: vi.fn(() => Promise.reject(new Error('blocked'))),
    })
    const wrapper = await mountBoardView()
    await wrapper.get('[data-testid="fullscreen-btn"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="box-1"]').exists()).toBe(true)
    wrapper.unmount()
  })

  it('allows Undo from PodiumOverlay, restarts timer on refresh, hides timer after MC answer, and preserves newlines', async () => {
    vi.useFakeTimers()
    const baseSession = createMysteryBoxSession(makeDeterministicPack(), {
      packId: 'p1',
      packTitle: 'Demo',
      teams: ['Tim A', 'Tim B'],
      questionLimit: 2,
      shuffleBoxes: false,
      enableSurprises: false,
      basePoints: 100,
      timerSeconds: 15,
    })
    saveMysteryBoxSession(
      {
        ...baseSession,
        activeModal: {
          kind: 'QUESTION',
          boxNumber: 2,
          revealed: false,
          selectedChoice: null,
          resolved: false,
        },
      },
      window.sessionStorage,
    )
    const wrapper = await mountBoardView()
    expect(wrapper.find('[data-testid="question-modal"]').exists()).toBe(true)
    expect(wrapper.text()).toContain('00:15')
    expect(wrapper.get('[data-testid="question-prompt"]').classes()).toContain(
      'whitespace-pre-line',
    )

    vi.advanceTimersByTime(3000)
    await nextTick()
    expect(wrapper.text()).toContain('00:12')

    await wrapper.get('[data-testid="choice-B"]').trigger('click')
    await nextTick()
    expect(wrapper.find('[data-testid="timer-pill"]').exists()).toBe(false)
    await wrapper.get('[data-testid="next-board-btn"]').trigger('click')

    await wrapper.get('[data-testid="box-1"]').trigger('click')
    await wrapper.get('[data-testid="judge-correct-btn"]').trigger('click')
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(true)
    await wrapper.get('[data-testid="podium-undo-btn"]').trigger('click')
    expect(wrapper.find('[data-testid="podium-overlay"]').exists()).toBe(false)
    expect(
      wrapper.get('[data-testid="box-1"]').attributes('disabled'),
    ).toBeUndefined()
    wrapper.unmount()
    vi.useRealTimers()
  })

  it('syncs fullscreen state on mount, labels ±50 score controls, and hides empty footer on unresolved MC', async () => {
    const baseSession = createMysteryBoxSession(makeDeterministicPack(), {
      packId: 'p1',
      packTitle: 'Demo',
      teams: ['Tim A', 'Tim B'],
      questionLimit: 2,
      shuffleBoxes: false,
      enableSurprises: false,
      basePoints: 100,
      timerSeconds: 0,
    })
    saveMysteryBoxSession(baseSession, window.sessionStorage)
    Object.defineProperty(document, 'fullscreenElement', {
      configurable: true,
      value: document.documentElement,
    })
    try {
      const wrapper = await mountBoardView()
      expect(wrapper.get('[data-testid="fullscreen-btn"]').text()).toContain(
        'Keluar',
      )
      expect(wrapper.text()).toContain('-50')
      expect(wrapper.text()).toContain('+50')
      expect(wrapper.find('[role="button"] button').exists()).toBe(false)

      await wrapper.get('[data-testid="box-2"]').trigger('click')
      expect(
        wrapper.find('[data-testid="question-modal-footer"]').exists(),
      ).toBe(false)
      await wrapper.get('[data-testid="choice-B"]').trigger('click')
      expect(
        wrapper.find('[data-testid="question-modal-footer"]').exists(),
      ).toBe(true)
      wrapper.unmount()
    } finally {
      Object.defineProperty(document, 'fullscreenElement', {
        configurable: true,
        value: null,
      })
    }
  })
})
