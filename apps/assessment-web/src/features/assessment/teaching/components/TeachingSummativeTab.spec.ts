// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { mount } from '@vue/test-utils'

const { canMock } = vi.hoisted(() => ({
  canMock: vi.fn((perm: string) => perm === 'assessment-items.rdm'),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: canMock }),
}))

import TeachingSummativeTab from './TeachingSummativeTab.vue'

function mountTab() {
  return mount(TeachingSummativeTab, {
    props: {
      teachingAssignmentId: 'ta-1',
      items: [],
      loading: false,
    },
    global: {
      stubs: {
        TeachingItemDialog: true,
        TeachingScorePanel: true,
        ScoreExchangeDialog: defineComponent({
          name: 'ScoreExchangeDialog',
          props: {
            open: Boolean,
            teachingAssignmentId: String,
            title: String,
          },
          emits: ['update:open', 'imported'],
          setup(props, { emit }) {
            return () =>
              h(
                'button',
                {
                  'data-test': 'score-exchange-stub',
                  'data-open': String(props.open),
                  'data-ta': props.teachingAssignmentId,
                  onClick: () => emit('imported'),
                },
                props.title,
              )
          },
        }),
      },
    },
  })
}

describe('TeachingSummativeTab', () => {
  it('opens ScoreExchangeDialog and refreshes after import when permitted', async () => {
    canMock.mockImplementation((perm: string) =>
      ['assessment-items.create', 'assessment-items.rdm'].includes(perm),
    )
    const wrapper = mountTab()

    const exchangeBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Impor / Ekspor'))
    expect(exchangeBtn?.exists()).toBe(true)

    await exchangeBtn?.trigger('click')
    const dialog = wrapper.find('[data-test="score-exchange-stub"]')
    expect(dialog.attributes('data-open')).toBe('true')
    expect(dialog.attributes('data-ta')).toBe('ta-1')

    await dialog.trigger('click')
    expect(wrapper.emitted('refresh')).toHaveLength(1)
  })

  it('hides Impor / Ekspor button without assessment-items.rdm permission', () => {
    canMock.mockImplementation(
      (perm: string) => perm === 'assessment-items.create',
    )
    const wrapper = mountTab()

    const exchangeBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Impor / Ekspor'))
    expect(exchangeBtn).toBeUndefined()
    expect(wrapper.find('[data-test="score-exchange-stub"]').exists()).toBe(
      false,
    )
  })
})
