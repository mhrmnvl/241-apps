// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { blankAchievement } from '../domain/formMappers'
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
  it('closes the question after a row is removed', async () => {
    const achievements = ref([
      { ...blankAchievement(), competitionName: 'Lomba A' },
      { ...blankAchievement(), competitionName: 'Lomba B' },
    ])
    const Host = defineComponent({
      components: { AchievementsStep, TooltipProvider },
      setup: () => ({ achievements, uploadAttachment: vi.fn() }),
      template:
        '<TooltipProvider><AchievementsStep v-model:achievements="achievements" :scholarships="[]" editable :upload-attachment="uploadAttachment" /></TooltipProvider>',
    })
    const wrapper = mount(Host)
    const dialog = { closeAlert: vi.fn(), setLoading: vi.fn() }
    wrapper.getComponent(ActionCell).vm.$emit('delete', dialog)
    await flushPromises()

    expect(dialog.closeAlert).toHaveBeenCalledOnce()
    expect(wrapper.text()).not.toContain('Lomba A')
    expect(wrapper.text()).toContain('Lomba B')
  })
})
