// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import type { DecreeSections } from '../types'
import DecreeSectionsEditor from './DecreeSectionsEditor.vue'

function sampleDecree(): DecreeSections {
  return {
    headerTitle: 'SURAT KEPUTUSAN KEPALA MADRASAH',
    aboutTitle: 'PEMBENTUKAN PANITIA',
    considering: ['Poin menimbang A', 'Poin menimbang B'],
    recalling: ['UU Nomor 20 Tahun 2003'],
    noticing: [],
    decisions: [
      { ordinal: 'KESATU', content: 'Menetapkan panitia.' },
      { ordinal: 'KEDUA', content: 'Berlaku sejak ditetapkan.' },
    ],
    copies: ['Arsip'],
  }
}

describe('DecreeSectionsEditor', () => {
  it('supports adding, reordering, and removing decree items while keeping at least one decision', async () => {
    const wrapper = mount(DecreeSectionsEditor, {
      props: {
        modelValue: sampleDecree(),
        'onUpdate:modelValue': (value: DecreeSections) =>
          wrapper.setProps({ modelValue: value }),
      },
    })
    await flushPromises()

    await wrapper.get('[data-testid="decree-add-considering"]').trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue').considering).toHaveLength(3)

    await wrapper
      .get('[data-testid="decree-considering-move-up-1"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue').considering?.[0]).toBe(
      'Poin menimbang B',
    )
    expect(wrapper.props('modelValue').considering?.[1]).toBe(
      'Poin menimbang A',
    )

    await wrapper
      .get('[data-testid="decree-decisions-remove-1"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue').decisions).toHaveLength(1)

    const remainingDeleteBtn = wrapper.get(
      '[data-testid="decree-decisions-remove-0"]',
    )
    expect((remainingDeleteBtn.element as HTMLButtonElement).disabled).toBe(
      true,
    )

    await wrapper.get('[data-testid="decree-add-decision"]').trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue').decisions).toHaveLength(2)
    expect(wrapper.props('modelValue').decisions[1]?.ordinal).toBe('KEDUA')

    wrapper.unmount()
  })

  it('inserts placeholder tokens into the focused field and tolerates optional list fields', async () => {
    const wrapper = mount(DecreeSectionsEditor, {
      props: {
        modelValue: {
          headerTitle: 'SURAT KEPUTUSAN',
          aboutTitle: 'TENTANG ',
          decisions: [{ ordinal: 'KESATU', content: 'Isi awal' }],
        },
        placeholders: [{ token: '{{tahun_ajaran}}', label: 'Tahun Ajaran' }],
        'onUpdate:modelValue': (value: DecreeSections) =>
          wrapper.setProps({ modelValue: value }),
      },
    })
    await flushPromises()

    await wrapper
      .get('[data-testid="placeholder-chip-{{tahun_ajaran}}"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue').aboutTitle).toBe(
      'TENTANG {{tahun_ajaran}}',
    )

    await wrapper.get('[data-testid="decree-add-copies"]').trigger('click')
    await flushPromises()
    expect(wrapper.props('modelValue').copies).toEqual([''])

    wrapper.unmount()
  })

  it('keeps floating label active on Tentang and Isi Keputusan fields', async () => {
    const wrapper = mount(DecreeSectionsEditor, {
      props: {
        modelValue: {
          headerTitle: '',
          aboutTitle: '',
          considering: [''],
          decisions: [{ ordinal: 'KESATU', content: '' }],
        },
        'onUpdate:modelValue': (value: DecreeSections) =>
          wrapper.setProps({ modelValue: value }),
      },
    })
    await flushPromises()

    const formItems = wrapper.findAll('[data-slot="form-item"]')
    const aboutField = formItems.find((item) =>
      item.find('[data-slot="ff-label"]').text().includes('Tentang'),
    )
    const decisionContentField = formItems.find((item) =>
      item.find('[data-slot="ff-label"]').text().includes('Isi Keputusan'),
    )

    expect(aboutField).toBeDefined()
    expect(decisionContentField).toBeDefined()
    expect(aboutField?.classes()).not.toContain('ff-empty')
    expect(decisionContentField?.classes()).not.toContain('ff-empty')

    wrapper.unmount()
  })
})
