// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Classroom } from '@/features/academic/classroom'
import type { Extracurricular } from '../types'

const api = vi.hoisted(() => ({
  members: vi.fn(),
  saveMembers: vi.fn(),
}))

vi.mock('../api/extracurricularApi', () => ({
  extracurricularApi: api,
}))

vi.mock('@/features/academic/classroom', () => ({
  studentEnrollmentApi: {
    list: vi.fn().mockResolvedValue([
      {
        id: 'e1',
        classroomId: 'c7a',
        student: { nis: '1', user: { profile: { name: 'Budi' } } },
      },
      {
        id: 'e2',
        classroomId: 'c7a',
        student: { nis: '2', user: { profile: { name: 'Ahmad' } } },
      },
    ]),
  },
}))

import ExtracurricularMembersDialog from './ExtracurricularMembersDialog.vue'

const MOCK_ITEM: Extracurricular = {
  id: 'ex-1',
  name: 'Pramuka',
  description: null,
  supervisorEmployeeId: null,
  schedules: [],
  memberCount: 2,
}

const MOCK_CLASSROOMS: Classroom[] = [
  {
    id: 'c7a',
    code: '7A',
    displayName: '7A',
    name: '7A',
    capacity: 30,
    isActive: true,
    academicYearId: 'ay-1',
    gradeId: 'g-7',
    academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
    grade: { id: 'g-7', name: '7', level: 7, isActive: true },
    classroomSupervisors: [],
  },
]

async function openDialog() {
  api.members.mockResolvedValue(['e1', 'e2'])
  api.saveMembers.mockResolvedValue(['e2'])
  const wrapper = mount(ExtracurricularMembersDialog, {
    props: {
      open: false,
      item: MOCK_ITEM,
      semesterId: 'sem-1',
      classrooms: MOCK_CLASSROOMS,
      canReadEnrollments: true,
    },
    attachTo: document.body,
  })
  await wrapper.setProps({ open: true })
  await flushPromises()
  return wrapper
}

afterEach(() => {
  api.members.mockReset()
  api.saveMembers.mockReset()
  document.body.innerHTML = ''
})

function button(label: string) {
  const match = [...document.querySelectorAll('button')].find(
    (b) => b.textContent?.trim() === label,
  )
  if (!match) throw new Error(`Missing button: ${label}`)
  return match
}

describe('ExtracurricularMembersDialog', () => {
  it('blocks saving after a failed load until retry succeeds', async () => {
    api.members.mockRejectedValueOnce(new Error('offline'))
    const wrapper = await openDialog()
    expect(button('Simpan').disabled).toBe(true)
    expect(document.body.textContent).not.toContain('Belum ada anggota')
    button('Coba lagi').click()
    await flushPromises()
    expect(button('Simpan').disabled).toBe(false)
    expect(document.body.textContent).toContain('Budi')
    wrapper.unmount()
  })

  it('ignores a late roster after the club and semester change', async () => {
    let finish!: (members: string[]) => void
    api.members.mockReturnValueOnce(
      new Promise<string[]>((resolve) => {
        finish = resolve
      }),
    )
    const wrapper = await openDialog()
    api.members.mockResolvedValueOnce(['e2'])
    await wrapper.setProps({
      item: { ...MOCK_ITEM, id: 'ex-2' },
      semesterId: 'sem-2',
    })
    await flushPromises()
    finish(['e1'])
    await flushPromises()
    expect(document.body.textContent).not.toContain('Budi')
    expect(document.body.textContent).toContain('Ahmad')
    wrapper.unmount()
  })

  it('lists the term members sorted by name', async () => {
    await openDialog()
    const names = [...document.querySelectorAll('li')].map((li) =>
      li.textContent?.replace(/\s+/g, ' ').trim(),
    )
    expect(names).toEqual(['Ahmad · 7A', 'Budi · 7A'])
    expect(api.members).toHaveBeenCalledWith('ex-1', 'sem-1')
  })

  it('saves the remaining members after removing one', async () => {
    const wrapper = await openDialog()
    const buttons = [...document.querySelectorAll('button')]
    const removeBtn = buttons.find(
      (b) => b.getAttribute('aria-label') === 'Keluarkan Budi',
    )
    if (!removeBtn) throw new Error('Remove button not found')
    removeBtn.click()
    await flushPromises()
    expect(api.saveMembers).not.toHaveBeenCalled()

    button('Simpan').click()
    await flushPromises()

    expect(api.saveMembers).toHaveBeenCalledWith(
      'ex-1',
      'sem-1',
      ['e2'],
      ['e1', 'e2'],
    )
    expect(wrapper.emitted('saved')).toHaveLength(1)
  })
})
