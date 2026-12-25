// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import CocurricularActivityDialog from './CocurricularActivityDialog.vue'

describe('CocurricularActivityDialog', () => {
  it('validates required dimension and description using Zod 4 and emits submit payload', async () => {
    const wrapper = mount(CocurricularActivityDialog, {
      props: {
        open: true,
        activity: {
          id: 'act-1',
          dimension: 'Keimanan',
          description: 'Kajian rutin',
          canEdit: true,
          submittedAt: null,
          submissionStatus: 'NOT_SUBMITTED',
        },
        dimensions: [{ group: 'Panca Cinta', label: 'Keimanan' }],
        saving: false,
      },
      global: {
        stubs: {
          DialogPortal: { template: '<div><slot /></div>' },
        },
      },
    })

    await flushPromises()
    const textarea = wrapper.find('textarea')
    expect(textarea.exists()).toBe(true)
    await textarea.setValue('Kajian akhlak mingguan')
    await wrapper.find('form#cocurricular-activity-form').trigger('submit')
    await flushPromises()

    expect(wrapper.emitted('submit')).toEqual([
      [
        {
          dimension: 'Keimanan',
          description: 'Kajian akhlak mingguan',
        },
      ],
    ])
  })
})
