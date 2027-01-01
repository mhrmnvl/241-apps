// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { h } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { academicSettingApi } from '@/features/academic/academic-setting'
import type { CurriculumSubject } from '../types'
import { curriculumSubjectRoutes } from '../routes'

const api = vi.hoisted(() => ({
  list: vi.fn(),
  listSubjects: vi.fn(),
  bulkUpdate: vi.fn(),
}))
vi.mock('../api/curriculumSubjectApi', () => ({ curriculumSubjectApi: api }))

function subject(id: string, name: string): CurriculumSubject {
  return {
    id,
    curriculumId: 'merdeka',
    subjectId: `${id}-subject`,
    subject: { id: `${id}-subject`, name },
    curriculum: {
      id: 'merdeka',
      name: 'Merdeka',
      academicYearId: 'year',
      isActive: true,
    },
    hoursPerWeek: 2,
    passingScore: 75,
  }
}

async function openPage(edit = true, readSettings = false) {
  const pinia = createPinia()
  useAuthStore(pinia).setUser({
    id: 'staff',
    username: 'staff',
    isActive: true,
    name: 'Staf',
    roles: [],
    permissions: [
      'curriculum-subjects.read',
      ...(edit
        ? [
            'curriculum-subjects.update',
            'curriculum-subjects.create',
            'curriculum-subjects.delete',
            'subjects.read',
          ]
        : []),
      ...(readSettings ? ['academic-settings.read'] : []),
    ],
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      ...curriculumSubjectRoutes,
      { path: '/elsewhere', component: { template: '<p>Halaman lain</p>' } },
    ],
  })
  await router.push('/academic/curriculum/merdeka/subject')
  const wrapper = mount(() => h(TooltipProvider, null, () => h(RouterView)), {
    attachTo: document.body,
    global: { plugins: [router, pinia, [VueQueryPlugin, { queryClient }]] },
  })
  cleanups.push(() => {
    wrapper.unmount()
    queryClient.clear()
  })
  await flushPromises()
  const button = (label: string) =>
    wrapper.findAll('button').find((item) => item.text() === label)
  const field = (label: string) =>
    wrapper.get<HTMLInputElement>(`table input[aria-label="${label}"]`)
  return { wrapper, router, queryClient, button, field }
}

const cleanups: (() => void)[] = []
const rows = [subject('fiqh', 'Fikih'), subject('arabic', 'Bahasa Arab')]

beforeEach(() => {
  api.list.mockReset().mockResolvedValue(rows)
  api.listSubjects.mockReset().mockResolvedValue([])
  api.bulkUpdate.mockReset().mockResolvedValue({ updated: 2 })
})

afterEach(() => {
  for (const cleanup of cleanups.splice(0)) cleanup()
  vi.restoreAllMocks()
})

it('saves only changed cells once, including rows hidden by search', async () => {
  const { wrapper, field, button } = await openPage()
  await field('Jam/Minggu Fikih').setValue('4')
  await field('KKM Bahasa Arab').setValue('81')
  await field('KKM Bahasa Arab').trigger('keydown', { key: 'Enter' })
  expect(button('Tambah')).toBeUndefined()
  expect(wrapper.text()).toContain('2 mapel diubah')
  const search = wrapper.get<HTMLInputElement>(
    'input[aria-label="Cari mata pelajaran..."]',
  )
  await search.setValue('Fikih')
  expect(
    wrapper.find('table input[aria-label="KKM Bahasa Arab"]').exists(),
  ).toBe(false)
  expect(field('Jam/Minggu Fikih').element.value).toBe('4')
  expect(wrapper.text()).toContain('2 mapel diubah')
  await button('Simpan')?.trigger('click')
  await flushPromises()
  expect(api.bulkUpdate).toHaveBeenCalledExactlyOnceWith([
    { id: 'fiqh', hoursPerWeek: 4 },
    { id: 'arabic', passingScore: 81 },
  ])
  expect(button('Simpan')).toBeUndefined()
})

it.each([
  ['Jam/Minggu Fikih', '', 'Jam per minggu wajib diisi.'],
  ['Jam/Minggu Fikih', '0', 'Minimal 1 jam per minggu.'],
  ['KKM Bahasa Arab', '101', 'KKM maksimal 100.'],
])(
  'shows the error for %s with %j and restores on cancel',
  async (label, value, message) => {
    const { wrapper, field, button } = await openPage()
    await field(label).setValue(value)
    expect(field(label).attributes('aria-invalid')).toBe('true')
    expect(wrapper.text()).toContain(message)
    expect(button('Simpan')?.attributes('disabled')).toBeDefined()
    await button('Batal')?.trigger('click')
    expect(field(label).element.value).toBe(
      label.startsWith('KKM') ? '75' : '2',
    )
    expect(button('Simpan')).toBeUndefined()
    expect(api.bulkUpdate).not.toHaveBeenCalled()
  },
)

it('keeps local input on a refetch and a failed save; only dirty navigation asks', async () => {
  api.bulkUpdate.mockRejectedValueOnce({
    response: { status: 400, data: { message: 'Sambungan terputus.' } },
  })
  const { wrapper, field, button, router, queryClient } = await openPage()
  await field('Jam/Minggu Fikih').setValue('4')
  api.list.mockResolvedValue([
    { ...rows[0], hoursPerWeek: 3, passingScore: 80 },
    rows[1],
  ])
  await queryClient.refetchQueries()
  await flushPromises()
  expect(field('Jam/Minggu Fikih').element.value).toBe('4')
  expect(field('KKM Fikih').element.value).toBe('80')
  await button('Simpan')?.trigger('click')
  await flushPromises()
  expect(field('Jam/Minggu Fikih').element.value).toBe('4')
  expect(wrapper.text()).toContain('Sambungan terputus.')
  const leaving = router.push('/elsewhere')
  await flushPromises()
  expect(document.body.textContent).toContain('Tinggalkan halaman ini?')
  const cancelLeave = Array.from(
    document.querySelectorAll('[role="alertdialog"] button'),
  ).find((item) => item.textContent?.trim() === 'Batal')
  expect(cancelLeave).toBeDefined()
  cancelLeave?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
  await leaving
  expect(router.currentRoute.value.path).toBe(
    '/academic/curriculum/merdeka/subject',
  )
  await button('Simpan')?.trigger('click')
  await flushPromises()
  await router.push('/elsewhere')
  expect(wrapper.text()).toContain('Halaman lain')
  expect(document.body.textContent).not.toContain('Tinggalkan halaman ini?')
})

it('shows numbers without update permission', async () => {
  const { wrapper, button } = await openPage(false)
  expect(wrapper.findAll('table input[type="number"]')).toHaveLength(0)
  expect(wrapper.get('tbody tr').text()).toMatch(/Fikih.*2.*75/)
  expect(button('Simpan')).toBeUndefined()
})

it('shares changes between the mobile cards and desktop cells', async () => {
  const { wrapper, field, button } = await openPage()
  const cell = wrapper
    .findAll<HTMLInputElement>('input[aria-label="KKM Fikih"]')
    .find((input) => !input.element.closest('table'))
  expect(cell).toBeDefined()
  await cell?.setValue('85')
  expect(field('KKM Fikih').element.value).toBe('85')
  expect(wrapper.text()).toContain('1 mapel diubah')
  await button('Simpan')?.trigger('click')
  await flushPromises()
  expect(api.bulkUpdate).toHaveBeenCalledExactlyOnceWith([
    { id: 'fiqh', passingScore: 85 },
  ])
})

it.each([true, false])(
  'shows the settings score in the add dialog only with read permission (%s)',
  async (readSettings) => {
    const settings = vi
      .spyOn(academicSettingApi, 'getAcademicSetting')
      .mockResolvedValue({
        id: 'settings',
        defaultPassingScore: 83,
        weeklyHolidays: [0],
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
      })
    const { button } = await openPage(true, readSettings)
    await button('Tambah')?.trigger('click')
    await flushPromises()
    expect(document.body.textContent).toContain(
      readSettings
        ? 'Masuk dengan 2 jam per minggu dan KKM 83. Ubah langsung di tabel.'
        : 'Masuk dengan 2 jam per minggu. Ubah langsung di tabel.',
    )
    expect(settings).toHaveBeenCalledTimes(readSettings ? 1 : 0)
  },
)
