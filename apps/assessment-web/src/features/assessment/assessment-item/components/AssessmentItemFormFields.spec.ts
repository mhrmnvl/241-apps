// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { useForm } from '@mts241alikhlash/ui/form'
import AssessmentItemFormFields from './AssessmentItemFormFields.vue'

describe('AssessmentItemFormFields', () => {
  it('keeps the Tipe field visible in edit mode while hiding scope selects', () => {
    const Host = defineComponent({
      setup() {
        useForm({
          initialValues: {
            gradeId: 'g-1',
            classroomId: 'c-1',
            subjectId: 's-1',
            type: 'DAILY',
            name: 'UH 1',
            material: '',
            assessmentDate: '2026-08-01',
            maxScore: 100,
            kktp: null,
          },
        })
        return () =>
          h(AssessmentItemFormFields, {
            isEditing: true,
            isExamOnly: false,
            showRenameWarning: false,
            formError: null,
            gradeOptions: [{ value: 'g-1', label: 'VII' }],
            classroomOptions: [{ value: 'c-1', label: '7A' }],
            subjectOptions: [{ value: 's-1', label: 'Matematika' }],
            typeOptions: [
              { value: 'DAILY', label: 'Harian' },
              { value: 'ASSIGNMENT', label: 'Tugas' },
            ],
          })
      },
    })

    const wrapper = mount(Host)
    expect(wrapper.text()).toContain('Tipe')
    expect(wrapper.text()).not.toContain('Tingkat')
    expect(wrapper.text()).not.toContain('Kelas')
    expect(wrapper.text()).not.toContain('Mata Pelajaran')
  })
})
