// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { CoverImagePicker } from '@/features/post'
import { KindField } from '@/features/publishing'
import { makeTestUser } from '@/test/fixtures'
import { workApi } from '../api/workApi'
import { portalWorkRoutes } from '../routes'
import type { WorkAdmin } from '../types'

vi.mock('../api/workApi', () => ({
  workApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
  },
}))
vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))

const created: WorkAdmin = {
  id: 'work-1',
  kind: 'CALLIGRAPHY',
  title: 'Basmalah',
  body: null,
  imageFileId: 'file-1',
  imageAltText: 'Kaligrafi basmalah',
  studentName: 'Rafi',
  className: 'VIII-A',
  status: 'DRAFT',
  version: 0,
  createdAt: '2026-12-01T00:00:00Z',
  updatedAt: '2026-12-01T00:00:00Z',
}

async function openNew() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: portalWorkRoutes,
  })
  await router.push('/admin/works/new')
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser(['portal-works.create', 'portal-works.update']),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  const wrapper = mount(RouterView, {
    global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  const save = async () => {
    await wrapper
      .findAll('button')
      .find((item) => item.text() === 'Simpan')
      ?.trigger('click')
    await flushPromises()
  }
  return { wrapper, router, save }
}

describe('WorkFormView', () => {
  beforeEach(() => {
    vi.resetAllMocks()
    vi.mocked(workApi.create).mockResolvedValue(created)
    vi.mocked(workApi.get).mockResolvedValue(created)
  })

  it('needs a text or a picture, and words for the picture', async () => {
    const { wrapper, router, save } = await openNew()
    expect(wrapper.text()).toContain(
      'Cukup nama depan dan kelas. Pastikan orang tua sudah mengizinkan.',
    )
    wrapper
      .getComponent(KindField)
      .getComponent({ name: 'SelectRoot' })
      .vm.$emit('update:modelValue', 'CALLIGRAPHY')
    await wrapper.get('input[name="title"]').setValue('Basmalah')
    await wrapper.get('input[name="studentName"]').setValue('Rafi')
    await wrapper.get('input[name="className"]').setValue('VIII-A')
    await save()
    expect(wrapper.text()).toContain('Isi teks atau pilih gambar.')

    const picker = wrapper.getComponent(CoverImagePicker)
    picker.vm.$emit('update:fileId', 'file-1')
    await save()
    expect(wrapper.text()).toContain('Teks alternatif wajib diisi.')
    expect(workApi.create).not.toHaveBeenCalled()

    picker.vm.$emit('update:altText', 'Kaligrafi basmalah')
    await save()
    expect(workApi.create).toHaveBeenCalledWith({
      kind: 'CALLIGRAPHY',
      title: 'Basmalah',
      body: null,
      imageFileId: 'file-1',
      imageAltText: 'Kaligrafi basmalah',
      studentName: 'Rafi',
      className: 'VIII-A',
    })
    expect(router.currentRoute.value.path).toBe('/admin/works/work-1')
  })
})
