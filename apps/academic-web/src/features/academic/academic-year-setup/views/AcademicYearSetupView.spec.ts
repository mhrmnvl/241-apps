// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { academicYearApi } from '@/features/academic/academic-year'
import { semesterApi } from '@/features/academic/semester'
import { academicYearSetupApi } from '../api/academicYearSetupApi'
import { academicYearSetupRoutes } from '../routes'

const years = [
  { id: 'old', name: '2025/2026', startYear: 2025, isActive: false },
  { id: 'new', name: '2027/2028', startYear: 2027, isActive: false },
  { id: 'current', name: '2026/2027', startYear: 2026, isActive: true },
]
const complete = { source: 6, target: 6, missing: 0 }
const empty = { source: 6, target: 0, missing: 6 }
const progress = {
  semesters: complete,
  classrooms: complete,
  curricula: complete,
  curriculumSubjects: { source: 28, target: 24, missing: 4 },
  gradesWithoutCurriculum: 0,
  enrollments: { source: 240, target: 180 },
  homeroomTeachers: empty,
  teachingAssignments: empty,
  schedules: empty,
}
const cleanup: (() => void)[] = []

async function open(
  permissions: string[],
  classrooms = complete,
  options = years,
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'officer',
    username: 'officer',
    isActive: true,
    roles: [],
    permissions: [
      'academic-years.update',
      'academic-years.read',
      ...permissions,
    ],
  })
  vi.spyOn(academicYearApi, 'list').mockResolvedValue(options)
  const status = vi
    .spyOn(academicYearSetupApi, 'status')
    .mockResolvedValue({ ...progress, classrooms })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      ...academicYearSetupRoutes,
      { path: '/:pathMatch(.*)*', component: RouterView },
    ],
  })
  await router.push('/academic/academic-year/setup')
  const wrapper = mount(
    { render: () => h(TooltipProvider, null, () => h(RouterView)) },
    {
      attachTo: document.body,
      global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
    },
  )
  cleanup.push(() => {
    wrapper.unmount()
    queryClient.clear()
  })
  await flushPromises()
  return { wrapper, router, status }
}

function button(label: string) {
  return Array.from(document.querySelectorAll('button')).find(
    (item) => item.textContent.trim() === label,
  )
}

describe('academic year setup', () => {
  afterEach(() => {
    cleanup.splice(0).forEach((dispose) => dispose())
    vi.restoreAllMocks()
  })

  it('targets the active year when it is newest and links to the next year', async () => {
    const { wrapper, router } = await open(
      [],
      complete,
      years.filter((year) => year.id !== 'new'),
    )
    expect(router.currentRoute.value.query).toMatchObject({
      sourceAcademicYearId: 'old',
      targetAcademicYearId: 'current',
    })
    expect(wrapper.text()).toContain(
      'Tahun ajaran sesudah 2026/2027 belum dibuat. Buat di Tahun Ajaran.',
    )
    expect(wrapper.get('p a').attributes('href')).toBe(
      '/academic/academic-year',
    )
  })

  it('shows all steps with the previous year and no unauthorized actions', async () => {
    const { wrapper, router } = await open([
      'curricula.create',
      'curricula.update',
    ])
    expect(router.currentRoute.value.query).toMatchObject({
      sourceAcademicYearId: 'current',
      targetAcademicYearId: 'new',
    })
    expect(wrapper.text()).not.toContain('Tahun ajaran sesudah')
    expect(wrapper.findAll('ol > li')).toHaveLength(8)
    expect(wrapper.text()).toContain('6 dari 6 kelas sudah ada')
    expect(wrapper.text()).toContain('4 mapel belum masuk kurikulum')
    expect(wrapper.text()).toContain(
      '180 siswa sudah ditempatkan. Tahun asal punya 240 siswa, termasuk yang lulus.',
    )
    expect(wrapper.text()).toContain('Aktifkan tahun ajaran')
    expect(button('Salin dari 2026/2027')).toBeUndefined()
  })

  it.each([true, false])(
    'links to the first target semester when present: %s',
    async (present) => {
      const academicYear = years[1]
      const first = {
        id: 'first',
        academicYear,
        academicYearId: academicYear.id,
        type: { id: 'odd', name: 'Ganjil', sequence: 1, code: 'ODD' as const },
        typeId: 'odd',
        isActive: false,
      }
      const last = {
        ...first,
        id: 'last',
        type: { ...first.type, sequence: 2 },
      }
      vi.spyOn(semesterApi, 'list').mockResolvedValue(
        present ? [last, first] : [],
      )
      const { wrapper } = await open(['semesters.read'])
      const links = wrapper
        .findAll('ol a')
        .map((link) => link.attributes('href'))
      for (const page of ['lesson', 'teaching-assignment']) {
        expect(links).toContain(
          `/learning/${page}${present ? '?semesterId=first' : ''}`,
        )
      }
    },
  )

  it('explains why assignments cannot be copied without classes', async () => {
    const { wrapper } = await open(['teaching-assignments.create'], empty)
    expect(wrapper.text()).toContain('Salin kelas dulu')
    expect(button('Salin dari 2026/2027')?.disabled).toBe(true)
  })

  it('previews every refusal, saves once, then reloads the steps', async () => {
    const copy = vi.spyOn(academicYearSetupApi, 'copy').mockResolvedValue({
      created: 2,
      skipped: 3,
      refused: Array.from({ length: 51 }, (_, index) => ({
        reason: 'TEACHER_NOT_ACTIVE',
        classroomCode: `VII-${index}`,
        teacherName: 'Ana',
        subjectName: 'IPA',
      })),
    })
    const { status } = await open(['teaching-assignments.create'])
    button('Salin dari 2026/2027')?.click()
    await flushPromises()
    const input = {
      sourceAcademicYearId: 'current',
      part: 'TEACHING_ASSIGNMENTS',
    }
    expect(copy).toHaveBeenCalledExactlyOnceWith('new', {
      ...input,
      isPreview: true,
    })
    expect(document.body.textContent).toContain('VII-50')
    expect(document.body.textContent).toContain('Guru tidak aktif')
    expect(document.body.textContent).toContain('2 akan ditambahkan')
    expect(document.body.textContent).toContain('3 sudah ada')
    const save = button('Simpan salinan')
    save?.click()
    save?.click()
    await flushPromises()
    expect(copy).toHaveBeenCalledTimes(2)
    expect(copy).toHaveBeenLastCalledWith('new', { ...input, isPreview: false })
    expect(status).toHaveBeenCalledTimes(2)
    expect(document.body.textContent).toContain('2 ditambahkan')
    expect(button('Simpan salinan')).toBeUndefined()
  })

  it('has no save action for an empty copy', async () => {
    vi.spyOn(academicYearSetupApi, 'copy').mockResolvedValue({
      created: 0,
      skipped: 6,
      refused: [],
    })
    await open(['teaching-assignments.create'])
    button('Salin dari 2026/2027')?.click()
    await flushPromises()
    expect(document.body.textContent).toContain('6 sudah ada')
    expect(button('Simpan salinan')).toBeUndefined()
  })

  it('links to year creation instead of sending an invalid pair', async () => {
    const { wrapper, status } = await open([], complete, years.slice(0, 1))
    expect(wrapper.text()).toContain('Buat tahun ajaran baru')
    expect(wrapper.get('a').attributes('href')).toBe('/academic/academic-year')
    expect(status).not.toHaveBeenCalled()
  })
})
