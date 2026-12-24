// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { semesterApi } from '@/features/lookup/semester'
import { reportFormatApi } from '@/features/assessment/rapor-format'
import { homeroomApi } from '../api/homeroomApi'

const authState = vi.hoisted(() => ({
  canManage: true,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.includes('homeroom-records.manage') ? authState.canManage : true,
  }),
  useAuthSession: () => ({
    hasPermission: () => true,
  }),
}))

vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: vi.fn(),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

vi.mock('@mts241alikhlash/ui/select', () => {
  const PassThrough = defineComponent({
    name: 'SelectPassThrough',
    setup(_, { slots }) {
      return () => slots.default?.()
    },
  })
  const SelectStub = defineComponent({
    name: 'SelectStub',
    props: {
      modelValue: { type: String, default: 'none' },
      disabled: { type: Boolean, default: false },
    },
    emits: ['update:modelValue'],
    setup(props, { emit, slots }) {
      return () =>
        h(
          'select',
          {
            value: props.modelValue,
            disabled: props.disabled,
            onChange: (event: Event) =>
              emit(
                'update:modelValue',
                (event.target as HTMLSelectElement).value,
              ),
          },
          slots.default?.(),
        )
    },
  })
  const OptionStub = defineComponent({
    name: 'OptionStub',
    props: { value: { type: String, required: true } },
    setup(props, { slots }) {
      return () => h('option', { value: props.value }, slots.default?.())
    },
  })
  return {
    Select: SelectStub,
    SelectTrigger: PassThrough,
    SelectValue: PassThrough,
    SelectContent: PassThrough,
    SelectItem: OptionStub,
  }
})

const baseStudent = (
  id: string,
  overrides: Partial<{
    worshipConduct: 'A' | 'B' | 'C' | 'D' | null
    moralConduct: 'A' | 'B' | 'C' | 'D' | null
    diligence: 'A' | 'B' | 'C' | 'D' | null
    sickDays: number
    homeroomNote: string | null
  }> = {},
) => ({
  enrollmentId: id,
  studentName: `Siswa ${id}`,
  studentNis: `10${id}`,
  studentNisn: `0099${id}`,
  gender: 'MALE' as const,
  extracurriculars: [],
  cocurriculars: [],
  parentContacts: [],
  achievements: [],
  worshipConduct: null,
  moralConduct: null,
  diligence: null,
  discipline: null,
  neatness: null,
  cleanliness: null,
  sickDays: 2,
  excusedDays: 0,
  absentDays: 0,
  homeroomNote: 'Catatan lama',
  promotionStatus: null,
  promotionTarget: null,
  ...overrides,
})

import HomeroomConductView from './HomeroomConductView.vue'

async function mountView() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/class-teacher/conduct', component: HomeroomConductView },
    ],
  })
  await router.push('/class-teacher/conduct')
  await router.isReady()
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(HomeroomConductView, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })
  await flushPromises()
  return wrapper
}

describe('HomeroomConductView', () => {
  let saveSpy: ReturnType<typeof vi.spyOn>
  let isLocked = false

  beforeEach(() => {
    vi.restoreAllMocks()
    authState.canManage = true
    isLocked = false
    vi.spyOn(reportFormatApi, 'getSettings').mockResolvedValue({
      printPlace: null,
      printDate: null,
      conductScale: [
        { letter: 'A', label: 'Sangat baik' },
        { letter: 'B', label: 'Baik' },
        { letter: 'C', label: 'Cukup' },
        { letter: 'D', label: 'Kurang' },
      ],
    })
    vi.spyOn(semesterApi, 'listAll').mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 'st-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 'st-1', name: 'Ganjil', sequence: 1 },
      },
    ])
    vi.spyOn(homeroomApi, 'getClassrooms').mockResolvedValue([
      {
        id: 'c7a',
        code: '7A',
        name: null,
        gradeId: 'g7',
        gradeName: 'Kelas 7',
        gradeLevel: 7,
      },
    ])
    vi.spyOn(homeroomApi, 'getData').mockImplementation(() =>
      Promise.resolve({
        classroomId: 'c7a',
        semesterId: 'sem-1',
        isEvenSemester: false,
        isLocked,
        cocurricularActivityCount: 0,
        students: [
          baseStudent('a', { worshipConduct: 'B', moralConduct: 'A' }),
          baseStudent('b'),
        ],
      }),
    )
    saveSpy = vi.spyOn(homeroomApi, 'saveData').mockResolvedValue({ saved: 1 })
  })

  it('renders conduct columns, saves modified rows including clearing to null, and preserves other fields', async () => {
    const wrapper = await mountView()
    expect(wrapper.text()).toContain('Sikap Siswa')
    expect(wrapper.text()).toContain('Ibadah')
    expect(wrapper.text()).toContain('Akhlak')
    expect(wrapper.text()).toContain('Kerajinan')

    const selects = wrapper.findAll('table select')
    expect(selects).toHaveLength(6)
    expect((selects[0].element as HTMLSelectElement).value).toBe('B')
    expect((selects[1].element as HTMLSelectElement).value).toBe('A')
    expect((selects[2].element as HTMLSelectElement).value).toBe('none')

    expect(wrapper.find('table').text()).toContain('Kurang')
    expect(wrapper.find('table').text()).not.toContain('Perlu bimbingan')

    const saveButton = () =>
      wrapper.findAll('button').find((b) => b.text().includes('Simpan'))
    expect(saveButton()?.attributes('disabled')).toBeDefined()

    await selects[0].setValue('none')
    expect(saveButton()?.attributes('disabled')).toBeUndefined()

    await selects[2].setValue('C')
    await saveButton()!.trigger('click')
    await flushPromises()

    expect(saveSpy).toHaveBeenCalledTimes(1)
    expect(saveSpy).toHaveBeenCalledWith(
      'c7a',
      [
        expect.objectContaining({
          enrollmentId: 'a',
          worshipConduct: null,
          moralConduct: 'A',
          diligence: 'C',
          sickDays: 2,
          homeroomNote: 'Catatan lama',
        }),
      ],
      'sem-1',
    )
    wrapper.unmount()
  })

  it('resets dirty state when value is reverted to original', async () => {
    const wrapper = await mountView()
    const selects = wrapper.findAll('table select')
    const saveButton = () =>
      wrapper.findAll('button').find((b) => b.text().includes('Simpan'))

    await selects[0].setValue('A')
    expect(saveButton()?.attributes('disabled')).toBeUndefined()

    await selects[0].setValue('B')
    expect(saveButton()?.attributes('disabled')).toBeDefined()
    wrapper.unmount()
  })

  it('hides save button and disables selects when classroom is locked', async () => {
    isLocked = true
    const wrapper = await mountView()
    const saveButton = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan'))
    expect(saveButton).toBeUndefined()
    for (const select of wrapper.findAll('table select')) {
      expect(select.attributes('disabled')).toBeDefined()
    }
    wrapper.unmount()
  })
})
