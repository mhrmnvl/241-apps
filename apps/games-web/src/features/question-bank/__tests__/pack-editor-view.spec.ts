// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it } from 'vitest'
import { createSeedPacks } from '../domain/seed-packs'
import { createMemoryPackStore } from '@/shared/storage/pack-store'
import { setQuestionBankStoreForTesting } from '../composables/useQuestionBank'
import PackEditorView from '../views/PackEditorView.vue'

describe('PackEditorView', () => {
  it('requires confirmation before deleting a question and reloads when packId route param changes', async () => {
    const seeds = createSeedPacks()
    const packA = seeds[0]
    const packB = seeds[1]
    expect(packA).toBeDefined()
    expect(packB).toBeDefined()
    if (!packA || !packB) return
    setQuestionBankStoreForTesting(createMemoryPackStore([packA, packB]))
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/bank-soal',
          name: 'question-bank',
          component: { template: '<div />' },
        },
        {
          path: '/bank-soal/:packId',
          name: 'question-bank-editor',
          component: PackEditorView,
        },
        {
          path: '/main/kotak-bernomor',
          name: 'mystery-box-setup',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push({
      name: 'question-bank-editor',
      params: { packId: packA.id },
    })
    await router.isReady()

    const wrapper = mount(PackEditorView, {
      global: {
        plugins: [router],
        stubs: { Teleport: { template: '<div><slot /></div>' } },
      },
    })
    await flushPromises()
    expect(wrapper.text()).toContain(packA.title)
    expect(wrapper.findAll('[data-testid="question-item"]')).toHaveLength(12)
    expect(wrapper.html()).toContain('whitespace-pre-line')

    await wrapper
      .get('[data-testid="question-item"] button[aria-label="Hapus soal"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.findAll('[data-testid="question-item"]')).toHaveLength(12)
    await wrapper
      .get('[data-testid="confirm-delete-question-btn"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.findAll('[data-testid="question-item"]')).toHaveLength(11)

    await router.push({
      name: 'question-bank-editor',
      params: { packId: packB.id },
    })
    await flushPromises()
    expect(wrapper.text()).toContain(packB.title)
    expect(wrapper.findAll('[data-testid="question-item"]')).toHaveLength(12)
    wrapper.unmount()
  }, 15_000)
})
