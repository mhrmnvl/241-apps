// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { toast } from 'vue-sonner'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import type * as ClientsModule from '@/shared/api/clients'
import FilesView from './FilesView.vue'

const clientMocks = vi.hoisted(() => ({
  get: vi.fn(),
  post: vi.fn(),
  del: vi.fn(),
}))

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('@/shared/api/clients', async (importOriginal) => {
  const actual = await importOriginal<typeof ClientsModule>()
  return {
    ...actual,
    portalClient: {
      GET: clientMocks.get,
      POST: clientMocks.post,
      DELETE: clientMocks.del,
    },
  }
})

const SAMPLE_FILE = {
  id: 'file-1',
  filename: 'brochure.pdf',
  originalName: 'Brosur PPDB 2026.pdf',
  mimeType: 'application/pdf',
  sizeBytes: 204800,
  storageKey: 'admin/brochure.pdf',
  url: 'https://cdn.example.test/brochure.pdf',
  categoryId: null,
  uploadedById: 'user-1',
  createdAt: '2026-04-01T08:00:00Z',
}

function makeOkResponse<T>(data: T, status = 200) {
  return {
    data: { statusCode: status, message: 'OK', data },
    response: new Response(null, { status }),
  }
}

const mountedWrappers: ReturnType<typeof mount>[] = []

function mountView(permissions: string[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.setUser({
    id: 'user-1',
    username: 'admin',
    isActive: true,
    roles: [],
    permissions,
  })

  const Host = defineComponent({
    render: () => h(TooltipProvider, null, () => h(FilesView)),
  })
  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [
        pinia,
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
      stubs: {
        Teleport: {
          template: '<div><slot /></div>',
        },
      },
    },
  })
  mountedWrappers.push(wrapper)
  return wrapper
}

describe('FilesView', () => {
  afterEach(() => {
    while (mountedWrappers.length > 0) {
      mountedWrappers.pop()?.unmount()
    }
  })

  beforeEach(() => {
    vi.clearAllMocks()
    clientMocks.get.mockResolvedValue(makeOkResponse([SAMPLE_FILE]))
    clientMocks.post.mockResolvedValue(
      makeOkResponse(
        {
          ...SAMPLE_FILE,
          id: 'file-2',
          originalName: 'Panduan.pdf',
        },
        201,
      ),
    )
    clientMocks.del.mockResolvedValue({
      data: undefined,
      response: new Response(null, { status: 204 }),
    })
  })

  it('lists files via GET /files without schoolUnitId and renders metadata', async () => {
    const wrapper = mountView(['files.read', 'files.create', 'files.delete'])
    await flushPromises()

    expect(clientMocks.get).toHaveBeenCalledWith('/files')
    expect(wrapper.text()).toContain('Berkas & Dokumen')
    expect(wrapper.text()).toContain('Brosur PPDB 2026.pdf')
    expect(wrapper.text()).toContain('200 KB')
    expect(wrapper.text()).toContain('PDF')
    const download = wrapper.get('a[aria-label="Unduh Brosur PPDB 2026.pdf"]')
    expect(download.attributes('href')).toBe(SAMPLE_FILE.url)
  })

  it('uploads via POST /files/upload with query.appKey = ADMIN and multipart FormData', async () => {
    const wrapper = mountView(['files.read', 'files.create'])
    await flushPromises()

    const file = new File(['hello'], 'Panduan.pdf', { type: 'application/pdf' })
    const input = wrapper.get('input[type="file"]')
    Object.defineProperty(input.element, 'files', {
      value: [file],
      configurable: true,
    })
    await input.trigger('change')
    await flushPromises()

    expect(clientMocks.post).toHaveBeenCalledTimes(1)
    const call = clientMocks.post.mock.calls[0]
    expect(call?.[0]).toBe('/files/upload')
    const options = call?.[1] as
      | {
          params?: { query?: { appKey?: string } }
          bodySerializer?: () => FormData
        }
      | undefined
    expect(options?.params).toEqual({ query: { appKey: 'ADMIN' } })
    const form = options?.bodySerializer?.()
    expect(form).toBeInstanceOf(FormData)
    expect(form?.get('file')).toBe(file)
    expect(toast.success).toHaveBeenCalledWith('Berkas berhasil diunggah.')
  })

  it('rejects files larger than 5 MB before calling upload endpoint', async () => {
    const wrapper = mountView(['files.read', 'files.create'])
    await flushPromises()

    const oversized = new File(['x'], 'besar.pdf', { type: 'application/pdf' })
    Object.defineProperty(oversized, 'size', { value: 5 * 1024 * 1024 + 1 })
    const input = wrapper.get('input[type="file"]')
    Object.defineProperty(input.element, 'files', {
      value: [oversized],
      configurable: true,
    })
    await input.trigger('change')
    await flushPromises()

    expect(clientMocks.post).not.toHaveBeenCalled()
    expect(toast.error).toHaveBeenCalledWith(
      'Ukuran berkas melebihi batas maksimal 5 MB.',
    )
  })

  it('hides upload dropzone without files.create and delete button without files.delete', async () => {
    const wrapper = mountView(['files.read'])
    await flushPromises()

    expect(wrapper.find('[data-testid="file-upload-dropzone"]').exists()).toBe(
      false,
    )
    expect(wrapper.findComponent(ActionCell).exists()).toBe(false)
  })

  it('shows inline destructive Alert listing all references on 409 FILE_IN_USE and keeps file', async () => {
    clientMocks.del.mockResolvedValue({
      error: {
        statusCode: 409,
        code: 'FILE_IN_USE',
        message: 'File is currently referenced',
        data: {
          references: [
            { ownerType: 'post', title: 'PPDB 2026', isPublic: true },
            { ownerType: 'album', title: 'Upacara Bendera', isPublic: false },
            { ownerType: 'profile', title: '', isPublic: false },
          ],
        },
      },
      response: new Response(null, { status: 409 }),
    })

    const wrapper = mountView(['files.read', 'files.delete'])
    await flushPromises()

    const closeAlert = vi.fn()
    wrapper
      .getComponent(ActionCell)
      .vm.$emit('delete', { closeAlert, setLoading: vi.fn() })
    await flushPromises()

    expect(closeAlert).toHaveBeenCalled()

    expect(clientMocks.del).toHaveBeenCalledWith('/files/{id}', {
      params: { path: { id: 'file-1' } },
    })
    const alert = wrapper.get('[data-testid="file-in-use-alert"]')
    expect(alert.text()).toContain('Konten "PPDB 2026"')
    expect(alert.text()).toContain('Album "Upacara Bendera"')
    expect(alert.text()).toContain('Draf Profil Madrasah')
    expect(wrapper.text()).toContain('Brosur PPDB 2026.pdf')
  })
})
