// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it } from 'vitest'
import { setQuestionBankStoreForTesting } from '@/features/question-bank/composables/useQuestionBank'
import { createSeedPacks } from '@/features/question-bank/domain/seed-packs'
import { createMemoryPackStore } from '@/shared/storage/pack-store'
import { createMysteryBoxSession, finishGame } from '../domain/engine'
import {
  loadMysteryBoxSession,
  saveMysteryBoxSession,
} from '../domain/session-storage'
import MysteryBoxSetupView from '../views/MysteryBoxSetupView.vue'

describe('MysteryBoxSetupView', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
  })

  it('allows adding teams up to 4 and saves a new session into sessionStorage on start', async () => {
    setQuestionBankStoreForTesting(createMemoryPackStore())
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/main/kotak-bernomor',
          name: 'mystery-box-setup',
          component: MysteryBoxSetupView,
        },
        {
          path: '/main/kotak-bernomor/papan',
          name: 'mystery-box-board',
          component: { template: '<div />' },
        },
        {
          path: '/bank-soal',
          name: 'question-bank',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/main/kotak-bernomor')
    await router.isReady()

    const wrapper = mount(MysteryBoxSetupView, {
      global: { plugins: [router] },
    })
    await flushPromises()
    await wrapper.get('[data-testid="add-team-btn"]').trigger('click')
    expect(wrapper.findAll('[data-testid="team-name-input"]')).toHaveLength(3)

    await wrapper.get('[data-testid="start-game-btn"]').trigger('click')
    await flushPromises()
    expect(loadMysteryBoxSession(window.sessionStorage)).not.toBeNull()
    expect(router.currentRoute.value.path).toBe('/main/kotak-bernomor/papan')
  })

  it('does not show resume banner for an already finished session', async () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    setQuestionBankStoreForTesting(createMemoryPackStore([pack]))
    const finished = finishGame(
      createMysteryBoxSession(pack, {
        packId: pack.id,
        packTitle: pack.title,
        teams: ['Tim A', 'Tim B'],
        questionLimit: 4,
        shuffleBoxes: false,
        enableSurprises: false,
        basePoints: 100,
        timerSeconds: 0,
      }),
    )
    saveMysteryBoxSession(finished, window.sessionStorage)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/main/kotak-bernomor',
          name: 'mystery-box-setup',
          component: MysteryBoxSetupView,
        },
        { path: '/bank-soal', component: { template: '<div />' } },
      ],
    })
    await router.push('/main/kotak-bernomor')
    await router.isReady()

    const wrapper = mount(MysteryBoxSetupView, {
      global: { plugins: [router] },
    })
    await flushPromises()
    expect(wrapper.text()).not.toContain('Lanjutkan Sesi')
  })
})
