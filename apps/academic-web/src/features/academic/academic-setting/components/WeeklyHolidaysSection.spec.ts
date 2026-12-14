// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import WeeklyHolidaysSection from './WeeklyHolidaysSection.vue'

const DIALOG_STUBS = {
  Dialog: {
    props: ['open'],
    emits: ['update:open'],
    template:
      '<div v-if="open" data-testid="weekly-holidays-dialog"><slot /></div>',
  },
  DialogContent: { template: '<div><slot /></div>' },
  DialogHeader: { template: '<div><slot /></div>' },
  DialogTitle: { template: '<h3><slot /></h3>' },
  DialogDescription: { template: '<p><slot /></p>' },
  DialogBody: { template: '<div><slot /></div>' },
  DialogFooter: { template: '<div><slot /></div>' },
}

function mountSection(props: {
  draft: number[]
  isSaving: boolean
  canEdit?: boolean
}) {
  return mount(WeeklyHolidaysSection, {
    props,
    global: {
      stubs: DIALOG_STUBS,
    },
  })
}

describe('WeeklyHolidaysSection', () => {
  it('displays selected holidays and hides Edit button when canEdit is false', () => {
    const wrapper = mountSection({
      draft: [0, 6],
      isSaving: false,
      canEdit: false,
    })

    expect(wrapper.text()).toContain('Sabtu, Minggu')
    expect(wrapper.find('button').exists()).toBe(false)
    expect(
      wrapper.find('[data-testid="weekly-holidays-dialog"]').exists(),
    ).toBe(false)
  })

  it('opens modal, reflects checked days, and toggles clicked day', async () => {
    const wrapper = mountSection({
      draft: [0],
      isSaving: false,
      canEdit: true,
    })

    expect(
      wrapper.find('[data-testid="weekly-holidays-dialog"]').exists(),
    ).toBe(false)

    const editButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Edit')
    expect(editButton).toBeDefined()
    await editButton!.trigger('click')

    expect(
      wrapper.find('[data-testid="weekly-holidays-dialog"]').exists(),
    ).toBe(true)
    expect(wrapper.get('#holiday-0').attributes('data-state')).toBe('checked')
    expect(wrapper.get('#holiday-1').attributes('data-state')).toBe('unchecked')

    await wrapper.get('#holiday-1').trigger('click')
    expect(wrapper.emitted('toggle')).toEqual([[1]])
  })

  it('emits save and closes modal when Simpan is clicked', async () => {
    const wrapper = mountSection({
      draft: [0],
      isSaving: false,
      canEdit: true,
    })

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Edit')!
      .trigger('click')

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')!
      .trigger('click')

    expect(wrapper.emitted('save')).toHaveLength(1)
    expect(
      wrapper.find('[data-testid="weekly-holidays-dialog"]').exists(),
    ).toBe(false)
  })

  it('emits reset and closes modal when Batal is clicked', async () => {
    const wrapper = mountSection({
      draft: [0],
      isSaving: false,
      canEdit: true,
    })

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Edit')!
      .trigger('click')

    await wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Batal')!
      .trigger('click')

    expect(wrapper.emitted('reset')).toHaveLength(1)
    expect(
      wrapper.find('[data-testid="weekly-holidays-dialog"]').exists(),
    ).toBe(false)
  })
})
