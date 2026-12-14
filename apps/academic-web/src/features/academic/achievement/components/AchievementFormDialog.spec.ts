// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Achievement } from '../types'

const api = vi.hoisted(() => ({
  create: vi.fn().mockResolvedValue({}),
  update: vi.fn().mockResolvedValue({}),
}))

vi.mock('../api/achievementApi', () => ({
  achievementApi: api,
}))

vi.mock('@/features/academic/classroom', () => ({
  studentEnrollmentApi: {
    list: vi.fn().mockResolvedValue([]),
  },
}))

import AchievementFormDialog from './AchievementFormDialog.vue'

const MOCK_ITEM: Achievement = {
  id: 'a1',
  enrollmentId: 'e1',
  semesterId: 'sem-1',
  name: 'Juara MTQ',
  fieldId: 'f1',
  fieldName: 'Keagamaan',
  levelId: null,
  levelName: null,
  rank: 'Juara 1',
  achievedOn: '2026-11-20',
}

async function openDialog(target: Achievement | null) {
  const wrapper = mount(AchievementFormDialog, {
    props: {
      open: false,
      item: target,
      semesterId: 'sem-1',
      classrooms: [],
      fields: [{ id: 'f1', name: 'Keagamaan', sortOrder: 1, isActive: true }],
      levels: [],
      canReadEnrollments: true,
    },
    attachTo: document.body,
  })
  await wrapper.setProps({ open: true })
  await flushPromises()
  return wrapper
}

async function submitForm() {
  const form = document.querySelector('form')
  if (!form) throw new Error('Form not found')
  form.dispatchEvent(new Event('submit'))
  await flushPromises()
}

afterEach(() => {
  vi.clearAllMocks()
  document.body.innerHTML = ''
})

describe('AchievementFormDialog', () => {
  it('refuses to save without a student and a name', async () => {
    await openDialog(null)
    await submitForm()

    expect(document.body.textContent).toContain('Siswa wajib dipilih')
    expect(document.body.textContent).toContain('Nama prestasi wajib diisi')
    expect(api.create).not.toHaveBeenCalled()
  })

  it('updates the achievement of the same student and term', async () => {
    const wrapper = await openDialog(MOCK_ITEM)
    await submitForm()

    expect(api.update).toHaveBeenCalledWith('a1', {
      enrollmentId: 'e1',
      semesterId: 'sem-1',
      name: 'Juara MTQ',
      fieldId: 'f1',
      levelId: null,
      rank: 'Juara 1',
      achievedOn: '2026-11-20',
    })
    expect(wrapper.emitted('saved')).toHaveLength(1)
  })
})
