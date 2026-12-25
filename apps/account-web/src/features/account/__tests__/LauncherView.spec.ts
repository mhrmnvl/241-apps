// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { ref } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { SsoApp } from '@mts241alikhlash/platform/auth'

const ALL_TWELVE_APPS: SsoApp[] = [
  { key: 'academic', label: 'Akademik', url: 'http://localhost:5174' },
  { key: 'assessment', label: 'Penilaian', url: 'http://localhost:5175' },
  { key: 'exam', label: 'Ujian', url: 'http://localhost:5176' },
  { key: 'library', label: 'Perpustakaan', url: 'http://localhost:5185' },
  {
    key: 'counseling',
    label: 'BK & Kesantrian',
    url: 'http://localhost:5186',
  },
  { key: 'employee', label: 'Kepegawaian', url: 'http://localhost:5177' },
  { key: 'finance', label: 'Keuangan', url: 'http://localhost:5178' },
  { key: 'inventory', label: 'Inventaris', url: 'http://localhost:5179' },
  { key: 'correspondence', label: 'Persuratan', url: 'http://localhost:5184' },
  { key: 'admission', label: 'PPDB', url: 'http://localhost:5181' },
  { key: 'portal', label: 'Website Sekolah', url: 'http://localhost:5182' },
  { key: 'admin', label: 'Administrasi', url: 'http://localhost:5183' },
]

const appsRef = ref<SsoApp[]>([])
const loadMock = vi.fn().mockResolvedValue(undefined)
const upcomingMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthStore: () => ({
    user: { id: 'u1', username: 'admin', name: 'Budi Santoso' },
  }),
  useSsoApps: () => ({
    apps: appsRef,
    load: () => loadMock(),
  }),
}))

vi.mock('../services/agendaService', () => ({
  agendaService: {
    upcoming: (limit: number) => upcomingMock(limit),
  },
}))

import LauncherView from '../views/LauncherView.vue'

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', name: 'launcher', component: LauncherView },
      {
        path: '/profile',
        name: 'profile-view',
        component: { template: '<div />' },
      },
    ],
  })
}

describe('LauncherView', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
    appsRef.value = [...ALL_TWELVE_APPS]
    upcomingMock.mockResolvedValue([
      {
        id: 'ag-1',
        title: 'Upacara Bendera',
        startTime: '2026-12-10T07:00:00Z',
        endTime: null,
        location: 'Lapangan',
      },
    ])
  })

  it('renders 1-Card Bento portal with all 12 apps including library, counseling, and correspondence', async () => {
    const router = makeRouter()
    await router.push('/?denied=library')
    await router.isReady()

    const wrapper = mount(LauncherView, {
      global: { plugins: [router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Peluncur Aplikasi')
    expect(wrapper.text()).toContain('Budi')
    expect(wrapper.text()).toContain('Upacara Bendera')
    expect(wrapper.text()).toContain('Anda punya akses ke 12 aplikasi.')
    expect(wrapper.find('[role="alert"]').text()).toContain('Perpustakaan')

    const links = wrapper.findAll('ul li a')
    expect(links).toHaveLength(12)
    expect(wrapper.text()).toContain('Perpustakaan')
    expect(wrapper.text()).toContain('BK & Kesantrian')
    expect(wrapper.text()).toContain('Persuratan')
    expect(wrapper.text()).toContain('Website Sekolah')
  })

  it('syncs search query and category filter with URL query state', async () => {
    const router = makeRouter()
    await router.push('/')
    await router.isReady()

    const wrapper = mount(LauncherView, {
      global: { plugins: [router] },
    })
    await flushPromises()

    const input = wrapper.find('input[type="search"]')
    await input.setValue('perpustakaan')
    await flushPromises()

    expect(router.currentRoute.value.query.q).toBe('perpustakaan')
    expect(wrapper.findAll('ul li a')).toHaveLength(1)
    expect(wrapper.text()).toContain('Perpustakaan')

    await input.setValue('tidak-ada-app')
    await flushPromises()
    expect(wrapper.text()).toContain(
      'Tidak ada aplikasi yang cocok dengan pencarian "tidak-ada-app".',
    )

    await input.setValue('')
    await flushPromises()

    await router.replace({ query: { category: 'Pengaturan' } })
    await flushPromises()
    expect(wrapper.findAll('ul li a')).toHaveLength(1)
    expect(wrapper.text()).toContain('Administrasi')
  })

  it('shows empty state when user has no linked apps', async () => {
    appsRef.value = []
    upcomingMock.mockResolvedValue([])
    const router = makeRouter()
    await router.push('/')
    await router.isReady()

    const wrapper = mount(LauncherView, {
      global: { plugins: [router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain(
      'Akun Anda belum terhubung ke aplikasi mana pun.',
    )
    expect(wrapper.text()).toContain(
      'Belum ada agenda madrasah dalam waktu dekat.',
    )
  })
})
