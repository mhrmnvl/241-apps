// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import MyLearningSectionView from './MyLearningSectionView.vue'
import { reportCardApi } from '../api/reportCardApi'
import type { MyLearningSummaryDto } from '../types'

const sampleSummary: MyLearningSummaryDto = {
  semesterId: 'sem-1',
  academicYearName: '2026/2027',
  semesterName: 'Ganjil',
  classroomCode: 'IX-A',
  absence: { sickDays: 2, excusedDays: 1, absentDays: 0 },
  personality: [
    { aspect: 'Ibadah', letter: 'A', description: 'Sangat Baik' },
    { aspect: 'Akhlak', letter: 'B', description: 'Baik' },
  ],
  homeroomNote: 'Pertahankan kedisiplinan belajar.',
  extracurriculars: [
    { name: 'Pramuka', predicate: 'A', description: 'Aktif dalam latihan' },
  ],
  cocurriculars: [
    {
      dimension: 'Cinta Ilmu',
      level: 'SB',
      predicate: 'Sangat Baik',
      description: 'Antusias saat diskusi',
    },
  ],
  cocurricularNote: 'Menunjukkan inisiatif yang baik.',
  achievements: [
    {
      name: 'Olimpiade Sains',
      field: 'IPA',
      level: 'Provinsi',
      rank: 'Juara 1',
    },
  ],
}

async function mountSection(path: string, learningSection: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path,
        name: learningSection,
        component: MyLearningSectionView,
        meta: { learningSection },
      },
    ],
  })
  await router.push(path)
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const Host = defineComponent({
    setup: () => () => h(TooltipProvider, null, () => h(MyLearningSectionView)),
  })
  const wrapper = mount(Host, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })
  await flushPromises()
  return wrapper
}

describe('MyLearningSectionView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('renders absence summary table for absence route', async () => {
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockResolvedValue(
      sampleSummary,
    )
    const wrapper = await mountSection('/my/absence', 'absence')
    expect(wrapper.text()).toContain('Kehadiran')
    expect(wrapper.text()).toContain('Sakit')
    expect(wrapper.text()).toContain('2 hari')
    expect(wrapper.text()).toContain('Izin')
    expect(wrapper.text()).toContain('1 hari')
    expect(wrapper.text()).toContain('Alpa')
    expect(wrapper.text()).toContain('0 hari')
  })

  it('renders conduct table and homeroom note for conduct route', async () => {
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockResolvedValue(
      sampleSummary,
    )
    const wrapper = await mountSection('/my/conduct', 'conduct')
    expect(wrapper.text()).toContain('Sikap')
    expect(wrapper.text()).toContain('Ibadah')
    expect(wrapper.text()).toContain('Catatan Wali Kelas')
    expect(wrapper.text()).toContain('Pertahankan kedisiplinan belajar.')
  })

  it('renders extracurricular list for extracurricular route', async () => {
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockResolvedValue(
      sampleSummary,
    )
    const wrapper = await mountSection('/my/extracurricular', 'extracurricular')
    expect(wrapper.text()).toContain('Ekstrakurikuler')
    expect(wrapper.text()).toContain('Pramuka')
    expect(wrapper.text()).toContain('Aktif dalam latihan')
    expect(wrapper.find('span.whitespace-normal').text()).toBe(
      'Aktif dalam latihan',
    )
    expect(wrapper.text()).not.toContain('Catatan Wali Kelas')
  })

  it('renders cocurricular list and cocurricular note for cocurricular route', async () => {
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockResolvedValue(
      sampleSummary,
    )
    const wrapper = await mountSection('/my/cocurricular', 'cocurricular')
    expect(wrapper.text()).toContain('Kokurikuler')
    expect(wrapper.text()).toContain('Cinta Ilmu')
    expect(wrapper.text()).toContain('Catatan Kokurikuler')
    expect(wrapper.text()).toContain('Menunjukkan inisiatif yang baik.')
  })

  it('renders achievements list for achievements route', async () => {
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockResolvedValue(
      sampleSummary,
    )
    const wrapper = await mountSection('/my/achievements', 'achievements')
    expect(wrapper.text()).toContain('Prestasi')
    expect(wrapper.text()).toContain('Olimpiade Sains')
    expect(wrapper.text()).toContain('Provinsi')
    expect(wrapper.text()).toContain('Juara 1')
  })

  it('displays error alert when summary fetch fails', async () => {
    vi.spyOn(reportCardApi, 'getMyLearningSummary').mockRejectedValue(
      new Error('Server gagal merespons'),
    )
    const wrapper = await mountSection('/my/conduct', 'conduct')
    expect(wrapper.text()).toContain('Hasil belajar belum bisa dimuat')
  })
})
