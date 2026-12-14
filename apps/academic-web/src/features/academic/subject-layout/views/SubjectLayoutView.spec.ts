// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import { Select } from '@mts241alikhlash/ui/select'

const layout = vi.hoisted(() => ({ get: vi.fn(), save: vi.fn() }))
vi.mock('../api/subjectLayoutApi', () => ({ subjectLayoutApi: layout }))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))
vi.mock('@/features/academic/grade', () => ({
  gradeApi: {
    list: vi
      .fn()
      .mockResolvedValue([{ id: 'g7', name: 'VII', level: 7, isActive: true }]),
  },
}))
vi.mock('@/features/academic/subject', () => ({
  subjectApi: {
    list: vi.fn().mockResolvedValue([
      {
        id: 'mtk',
        name: 'Matematika',
        code: 'MTK',
        _count: { teachingAssignments: 0, curriculumSubjects: 0 },
        teachingAssignments: [],
      },
      {
        id: 'tafsir',
        name: 'Tafsir',
        code: 'TFS',
        _count: { teachingAssignments: 0, curriculumSubjects: 0 },
        teachingAssignments: [],
      },
    ]),
  },
}))

import SubjectLayoutView from './SubjectLayoutView.vue'

describe('SubjectLayoutView', () => {
  it('loads the grade layout, edits a sub-group and saves it', async () => {
    layout.get.mockResolvedValue([
      { subjectId: 'tafsir', parentLabel: 'Al-Quran', sortOrder: 1 },
    ])
    layout.save.mockResolvedValue([])

    const wrapper = mount(SubjectLayoutView)
    await flushPromises()
    wrapper.findAllComponents(Select)[0]?.vm.$emit('update:modelValue', 'g7')
    await flushPromises()
    expect(wrapper.text()).toContain('Al-Quran')

    const click = async (label: string) => {
      await wrapper
        .findAll('button')
        .find((button) => button.text() === label)
        ?.trigger('click')
      await flushPromises()
    }
    await click('Ubah')
    await wrapper
      .find('input[aria-label="Sub-kelompok Matematika"]')
      .setValue('Eksakta')
    await flushPromises()
    await click('Simpan')

    expect(layout.save).toHaveBeenCalledWith('g7', [
      { subjectId: 'tafsir', parentLabel: 'Al-Quran', sortOrder: 1 },
      { subjectId: 'mtk', parentLabel: 'Eksakta', sortOrder: 2 },
    ])
    expect(wrapper.text()).toContain('Susunan mapel tersimpan.')
  })
})
