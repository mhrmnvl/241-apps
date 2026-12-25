// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { ServiceRequestError } from '@/shared/api/clients'
import { persisReportApi } from '../api/persisReportApi'
import type { PersisReportSettingDto } from '../types'
import PersisReportSettingView from './PersisReportSettingView.vue'

const SENTENCES = ['a', 'b', 'c', 'd', 'e']
const SETTING: PersisReportSettingDto = {
  subjectMapping: [
    { persisName: 'Tafsir', appSubject: "Tafsir Al-Qur'an" },
    { persisName: 'Akhlak', appSubject: null },
  ],
  bandDescriptions: [
    { persisName: 'Tafsir', descriptions: SENTENCES },
    { persisName: 'Akhlak', descriptions: SENTENCES },
  ],
  aboveTargetMin: 85,
  onTargetMin: 70,
}

async function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(PersisReportSettingView, {
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return wrapper
}

describe('PersisReportSettingView', () => {
  beforeEach(() => {
    vi.spyOn(persisReportApi, 'getSetting').mockResolvedValue(SETTING)
  })
  afterEach(() => vi.restoreAllMocks())

  it('saves the edited subjects, sentences and limits', async () => {
    const update = vi
      .spyOn(persisReportApi, 'updateSetting')
      .mockImplementation((body) => Promise.resolve(body))
    const wrapper = await mountView()

    await wrapper.get('[name="mapping-Akhlak"]').setValue('Akidah Akhlak')
    await wrapper.get('[name="mapping-Tafsir"]').setValue('')
    await wrapper.get('[id$="-Tafsir-4"]').setValue('Sangat paham.')
    await wrapper.get('[name="above-target"]').setValue('90')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(update.mock.calls[0]?.[0]).toEqual({
      subjectMapping: [
        { persisName: 'Tafsir', appSubject: null },
        { persisName: 'Akhlak', appSubject: 'Akidah Akhlak' },
      ],
      bandDescriptions: [
        {
          persisName: 'Tafsir',
          descriptions: ['a', 'b', 'c', 'd', 'Sangat paham.'],
        },
        { persisName: 'Akhlak', descriptions: SENTENCES },
      ],
      aboveTargetMin: 90,
      onTargetMin: 70,
    })
  })

  it('keeps the edits and shows the reason when saving fails', async () => {
    vi.spyOn(persisReportApi, 'updateSetting').mockRejectedValue(
      new ServiceRequestError(400, {
        code: 'PERSIS_TARGETS_INVALID',
        message: 'Persis targets invalid',
      }),
    )
    const wrapper = await mountView()
    const limit = wrapper.get<HTMLInputElement>('[name="on-target"]')
    await limit.setValue('95')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain(
      'batas ST harus lebih rendah dari batas MT',
    )
    expect(limit.element.value).toBe('95')
  })
})
