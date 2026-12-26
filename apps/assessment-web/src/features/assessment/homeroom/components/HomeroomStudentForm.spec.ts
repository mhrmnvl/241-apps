// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import { reportFormatApi } from '@/features/assessment/report-card-format'
import HomeroomStudentForm from './HomeroomStudentForm.vue'
import type { HomeroomStudentDto, StudentPersonalDataDto } from '../types'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

const baseStudent: HomeroomStudentDto = {
  enrollmentId: 'enr-1',
  studentName: 'Ahmad Fauzi',
  studentNis: '241001',
  studentNisn: '0012345678',
  gender: 'MALE',
  birthPlace: 'Garut',
  birthDate: '2012-03-04',
  parentContacts: [{ relation: 'FATHER', name: 'Budi', phone: '081234567890' }],
  extracurriculars: [
    { name: 'Pramuka', score: 90, grade: 'A', description: 'Aktif' },
    { name: '   ', score: null, grade: null, description: null },
  ],
  cocurriculars: [],
  achievements: [],
  worshipConduct: 'B',
  moralConduct: 'B',
  diligence: 'B',
  discipline: null,
  neatness: null,
  cleanliness: null,
  sickDays: 1,
  excusedDays: 0,
  absentDays: 0,
  homeroomNote: 'Terus tingkatkan.',
  cocurricularNote: null,
  promotionStatus: 'PROMOTED',
  promotionTarget: 'VIII',
}

const basePersonalData: StudentPersonalDataDto = {
  birthPlace: 'Garut',
  birthDate: '2012-03-04',
  gender: 'Laki-laki',
  religion: 'Islam',
  familyStatus: 'Anak Kandung',
  childOrder: 1,
  address: 'Jl. Merdeka 1',
  phone: '08123456789',
  previousSchool: 'SDN 1 Garut',
  admittedGrade: 'VII',
  admittedAt: '2025-07-15',
  fatherName: 'Budi',
  motherName: 'Siti',
  parentAddress: 'Jl. Merdeka 1',
  fatherJob: 'Petani',
  motherJob: 'Ibu Rumah Tangga',
  guardianName: null,
  guardianJob: null,
  guardianAddress: null,
}

function mountForm() {
  vi.spyOn(reportFormatApi, 'getSettings').mockResolvedValue({
    printPlace: null,
    printDate: null,
    conductScale: [
      { letter: 'A', label: 'Istimewa' },
      { letter: 'B', label: 'Baik' },
      { letter: 'C', label: 'Cukup' },
      { letter: 'D', label: 'Kurang' },
    ],
  })
  const onSave = { calls: [] as HomeroomStudentDto[] }
  const onSelect = { calls: [] as string[] }
  const Host = defineComponent({
    setup() {
      return () =>
        h(TooltipProvider, null, () =>
          h(HomeroomStudentForm, {
            student: baseStudent,
            students: [baseStudent],
            scores: [
              {
                subjectId: 'sub-1',
                name: 'Matematika',
                score: 88,
                predicate: 'B',
                isComplete: true,
                group: null,
              },
            ],
            summary: { total: 88, average: 88, rank: 1 },
            isEvenSemester: true,
            saving: false,
            studentNisn: '0012345678',
            personalData: basePersonalData,
            onSave: (s: HomeroomStudentDto) => onSave.calls.push(s),
            onSelect: (id: string) => onSelect.calls.push(id),
          }),
        )
    },
  })
  const wrapper = mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      stubs: {
        AlertDialogPortal: { template: '<div><slot /></div>' },
      },
    },
  })
  return { wrapper, onSave, onSelect }
}

describe('HomeroomStudentForm', () => {
  it('shows the phone numbers of the parents', async () => {
    const { wrapper } = mountForm()
    await flushPromises()
    expect(wrapper.text()).toContain('Telepon Ayah')
    expect(wrapper.text()).toContain('081234567890 (Budi)')
  })

  it('shows the extracurricular word of the report settings', async () => {
    const { wrapper } = mountForm()
    await flushPromises()
    expect(wrapper.text()).toContain('Istimewa')
  })

  it('renders Sekolah Asal from personal data and emits filtered extracurriculars on save', async () => {
    const { wrapper, onSave } = mountForm()
    await flushPromises()

    expect(wrapper.text()).toContain('Sekolah Asal')
    expect(wrapper.text()).toContain('SDN 1 Garut')

    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan'))
    expect(saveBtn).toBeDefined()
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(onSave.calls).toHaveLength(1)
    expect(onSave.calls[0]?.extracurriculars).toEqual([
      { name: 'Pramuka', score: 90, grade: 'A', description: 'Aktif' },
    ])
  })

  it('guards switching students when form has unsaved edits', async () => {
    const { wrapper, onSelect } = mountForm()
    await flushPromises()

    const formCmp = wrapper.findComponent(HomeroomStudentForm)

    formCmp.vm.go('enr-2')
    expect(onSelect.calls).toEqual(['enr-2'])

    const textarea = wrapper.find('textarea')
    await textarea.setValue('Catatan baru yang belum disimpan')
    await flushPromises()

    formCmp.vm.go('enr-3')
    await flushPromises()
    expect(onSelect.calls).toEqual(['enr-2'])
    expect(wrapper.text()).toContain('Buang perubahan?')

    const discardBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Buang'))
    await discardBtn?.trigger('click')
    await flushPromises()
    expect(onSelect.calls).toEqual(['enr-2', 'enr-3'])
  })
})
