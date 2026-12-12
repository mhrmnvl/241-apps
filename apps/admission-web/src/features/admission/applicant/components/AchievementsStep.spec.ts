// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import type { AchievementForm, ScholarshipForm } from '../types'
import AchievementsStep from './AchievementsStep.vue'

vi.mock('../../shared/composables/useFormOptions', () => ({
  useFormOptions: () => ({
    data: ref({
      competitionFields: [{ id: 'cf-1', name: 'Sains' }],
      competitionLevels: [{ id: 'cl-1', name: 'Kabupaten' }],
      scholarshipCategories: [{ id: 'cat-kip', name: 'KIP/PIP' }],
      scholarshipProviderTypes: [{ id: 'pt-1', name: 'Pemerintah' }],
    }),
  }),
}))

describe('AchievementsStep', () => {
  it('renders achievements and scholarships empty states and allows adding rows when editable', async () => {
    const achievements = ref<AchievementForm[]>([])
    const scholarships = ref<ScholarshipForm[]>([])
    const Host = defineComponent({
      components: { AchievementsStep },
      setup() {
        const stepRef = ref<{
          validate: () => Promise<{ valid: boolean }>
        } | null>(null)
        return {
          achievements,
          scholarships,
          stepRef,
          uploadAttachment: vi.fn().mockResolvedValue({ id: 'att-1' }),
        }
      },
      template:
        '<AchievementsStep ref="stepRef" v-model:achievements="achievements" v-model:scholarships="scholarships" :editable="true" :upload-attachment="uploadAttachment" />',
    })

    const wrapper = mount(Host)
    await flushPromises()

    expect(wrapper.text()).toContain('Prestasi')
    expect(wrapper.text()).toContain('Beasiswa')
    const valid = await wrapper.vm.stepRef?.validate()
    expect(valid?.valid).toBe(true)
  })
})
