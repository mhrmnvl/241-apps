// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ActionCell, ConfirmDialog } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { makeTestUser } from '@/test/fixtures'
import { storyApi } from '../api/storyApi'
import { portalStoryRoutes } from '../routes'
import type { StoryAdmin } from '../types'

vi.mock('../api/storyApi', () => ({
  storyApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    archive: vi.fn(),
    restore: vi.fn(),
    remove: vi.fn(),
  },
}))
vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))

const story: StoryAdmin = {
  id: 'story-1',
  kind: 'STUDENT',
  body: 'Saya senang belajar di sini.',
  name: 'Aisyah',
  detail: 'Kelas VIII',
  status: 'DRAFT',
  version: 4,
  createdAt: '2026-12-01T00:00:00Z',
  updatedAt: '2026-12-01T00:00:00Z',
}

const ALL = ['read', 'create', 'update', 'delete', 'publish']

async function open(path: string, actions = ALL) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: portalStoryRoutes,
  })
  await router.push(path)
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser(actions.map((action) => `portal-stories.${action}`)),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  const wrapper = mount(
    defineComponent({
      render: () => h(TooltipProvider, null, () => h(RouterView)),
    }),
    { global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] } },
  )
  await flushPromises()
  return { wrapper, router }
}

function button(wrapper: VueWrapper, label: string) {
  return wrapper.findAll('button').find((item) => item.text() === label)
}

async function press(wrapper: VueWrapper, label: string) {
  await button(wrapper, label)?.trigger('click')
  await flushPromises()
}

function rowActions(wrapper: VueWrapper) {
  return wrapper.getComponent(ActionCell).props('items') ?? []
}

describe('story list', () => {
  beforeEach(() => {
    vi.resetAllMocks()
    vi.mocked(storyApi.list).mockResolvedValue({
      data: [story],
      meta: { total: 1, page: 1, limit: 10 },
    })
  })

  it('asks for the kind and the status in the address', async () => {
    const { wrapper } = await open(
      '/admin/stories?kind=ALUMNI&status=PUBLISHED',
    )
    expect(storyApi.list).toHaveBeenCalledWith(
      expect.objectContaining({ kind: 'ALUMNI', status: 'PUBLISHED' }),
    )
    expect(wrapper.text()).toContain('Aisyah')
    expect(wrapper.text()).toContain('Siswa')
  })

  it('publishes a draft with its version', async () => {
    vi.mocked(storyApi.publish).mockResolvedValue(story)
    const { wrapper } = await open('/admin/stories')
    expect(rowActions(wrapper).map((item) => item.label)).toEqual(['Terbitkan'])
    rowActions(wrapper)[0]?.onClick()
    await flushPromises()
    expect(storyApi.publish).toHaveBeenCalledWith('story-1', { version: 4 })
  })

  it('offers only what the permissions allow', async () => {
    const { wrapper } = await open('/admin/stories', ['read'])
    expect(button(wrapper, 'Cerita Baru')).toBeUndefined()
    expect(rowActions(wrapper)).toEqual([])
    expect(wrapper.getComponent(ActionCell).props('hideEdit')).toBe(true)
    expect(wrapper.getComponent(ActionCell).props('hideDelete')).toBe(true)
  })

  it('restores a story from the trash', async () => {
    vi.mocked(storyApi.list).mockResolvedValue({
      data: [{ ...story, deletedAt: '2026-12-10T00:00:00Z' }],
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(storyApi.restore).mockResolvedValue(story)
    const { wrapper } = await open('/admin/stories')
    await press(wrapper, 'Tempat sampah')
    expect(storyApi.list).toHaveBeenLastCalledWith(
      expect.objectContaining({ includeDeleted: true }),
    )
    expect(rowActions(wrapper).map((item) => item.label)).toEqual(['Pulihkan'])
    rowActions(wrapper)[0]?.onClick()
    await flushPromises()
    expect(storyApi.restore).toHaveBeenCalledWith('story-1')
  })
})

describe('story form', () => {
  beforeEach(() => {
    vi.resetAllMocks()
    vi.mocked(storyApi.get).mockResolvedValue(story)
  })

  it('names every missing field and sends nothing', async () => {
    const { wrapper } = await open('/admin/stories/new')
    expect(wrapper.text()).toContain(
      'Cukup nama depan. Pastikan orang tua sudah mengizinkan.',
    )
    await press(wrapper, 'Simpan')
    for (const message of [
      'Pilih jenis cerita.',
      'Isi cerita wajib diisi.',
      'Nama wajib diisi.',
      'Keterangan wajib diisi.',
    ]) {
      expect(wrapper.text()).toContain(message)
    }
    expect(storyApi.create).not.toHaveBeenCalled()
  })

  it('saves the changes and publishes the version it got back', async () => {
    vi.mocked(storyApi.update).mockResolvedValue({ ...story, version: 5 })
    vi.mocked(storyApi.publish).mockResolvedValue({
      ...story,
      version: 6,
      status: 'PUBLISHED',
    })
    const { wrapper } = await open('/admin/stories/story-1')
    await wrapper.get('input[name="name"]').setValue(' Siti ')
    await press(wrapper, 'Terbitkan')
    expect(storyApi.update).toHaveBeenCalledWith('story-1', {
      kind: 'STUDENT',
      body: story.body,
      name: 'Siti',
      detail: story.detail,
      version: 4,
    })
    expect(storyApi.publish).toHaveBeenCalledWith('story-1', { version: 5 })
    expect(button(wrapper, 'Terbitkan')).toBeUndefined()
    expect(button(wrapper, 'Tarik ke draf')).toBeDefined()
  })

  it('keeps the typed text when someone else was faster', async () => {
    vi.mocked(storyApi.update).mockRejectedValue(
      new ServiceRequestError(409, { message: 'Version mismatch' }),
    )
    const { wrapper } = await open('/admin/stories/story-1')
    const name = wrapper.get<HTMLInputElement>('input[name="name"]')
    await name.setValue('Siti')
    await press(wrapper, 'Simpan')
    expect(wrapper.text()).toContain('Konflik pembaruan')
    expect(name.element.value).toBe('Siti')

    vi.mocked(storyApi.get).mockResolvedValue({
      ...story,
      name: 'Hana',
      version: 9,
    })
    await press(wrapper, 'Muat ulang')
    expect(name.element.value).toBe('Hana')
    expect(wrapper.text()).not.toContain('Konflik pembaruan')
  })

  it('asks before it leaves unsaved changes', async () => {
    const { wrapper, router } = await open('/admin/stories/story-1')
    await wrapper.get('input[name="name"]').setValue('Siti')
    void router.push('/admin/stories')
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/admin/stories/story-1')
    expect(wrapper.getComponent(ConfirmDialog).props('open')).toBe(true)
  })
})
