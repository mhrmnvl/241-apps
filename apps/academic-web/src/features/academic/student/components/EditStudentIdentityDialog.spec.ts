// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'

const api = vi.hoisted(() => ({
  getStudent: vi.fn(),
  updateStudent: vi.fn().mockResolvedValue({}),
}))

vi.mock('../api/studentApi', () => ({
  studentApi: {
    getStudent: api.getStudent,
    updateStudent: api.updateStudent,
  },
}))

import EditStudentIdentityDialog from './EditStudentIdentityDialog.vue'

async function openDialog(student: Record<string, unknown>) {
  api.getStudent.mockResolvedValue(student)
  const wrapper = mount(EditStudentIdentityDialog, {
    props: { open: false, studentId: 's1', grades: [] },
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
  await vi.waitFor(() => expect(api.updateStudent).toHaveBeenCalled())
}

afterEach(() => {
  vi.clearAllMocks()
  document.body.innerHTML = ''
})

describe('EditStudentIdentityDialog', () => {
  it('loads stored biodata via studentApi.getStudent and submits strict 0551c792 fields only', async () => {
    await openDialog({
      id: 's1',
      nis: '1001',
      nisn: '2002',
      childOrder: 2,
      siblingCount: 3,
      familyStatus: 'BIOLOGICAL',
      previousSchoolName: 'SD Contoh',
      previousSchoolNpsn: '20200001',
      previousSchoolAddress: 'Jl. Contoh',
      admittedAt: '2026-07-13T00:00:00.000Z',
      admittedGradeId: 'g7',
      gradeId: 'g8',
      status: 'ACTIVE',
    })
    await submitForm()

    expect(api.getStudent).toHaveBeenCalledWith('s1')
    expect(api.updateStudent).toHaveBeenCalledWith('s1', {
      nis: '1001',
      nisn: '2002',
      childOrder: 2,
      siblingCount: 3,
      familyStatus: 'BIOLOGICAL',
      previousSchoolName: 'SD Contoh',
      previousSchoolNpsn: '20200001',
      previousSchoolAddress: 'Jl. Contoh',
      admittedAt: '2026-07-13',
      admittedGradeId: 'g7',
    })
  })

  it('sends empty optional biodata fields as null', async () => {
    await openDialog({ id: 's1', nis: '1001', nisn: '2002' })
    await submitForm()

    expect(api.updateStudent).toHaveBeenCalledWith(
      's1',
      expect.objectContaining({
        childOrder: null,
        siblingCount: null,
        familyStatus: null,
        previousSchoolName: null,
        previousSchoolNpsn: null,
        previousSchoolAddress: null,
        admittedAt: null,
        admittedGradeId: null,
      }),
    )
  })
})
