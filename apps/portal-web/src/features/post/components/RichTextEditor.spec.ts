// @vitest-environment jsdom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { makeTestUser } from '@/__tests__/fixtures'
import {
  rememberDraftMediaPreview,
  resetDraftMediaPreviewsForTest,
} from '@/features/media'
import { mediaApi } from '@/features/media/api/mediaApi'
import RichTextEditor from './RichTextEditor.vue'
import RichTextToolbar from './RichTextToolbar.vue'

vi.mock('@/features/media/api/mediaApi', () => ({
  mediaApi: {
    listLibrary: vi.fn().mockResolvedValue([]),
    upload: vi.fn(),
  },
}))

describe('RichTextEditor', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    resetDraftMediaPreviewsForTest()
  })

  it('displays presigned previewUrl in NodeView while serializing canonical /portal/public/media/<uuid> HTML', async () => {
    const fileId = '123e4567-e89b-12d3-a456-426614174000'
    rememberDraftMediaPreview(fileId, 'https://s3.local/presigned-inline')

    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(makeTestUser(['portal-posts.update']))
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const emittedHtml: string[] = []
    const Host = defineComponent({
      render: () =>
        h(TooltipProvider, null, () =>
          h(RichTextEditor, {
            modelValue: '<p>Awal</p>',
            'onUpdate:modelValue': (val: string) => emittedHtml.push(val),
          }),
        ),
    })

    const wrapper = mount(Host, {
      global: {
        plugins: [pinia, [VueQueryPlugin, { queryClient }]],
        stubs: { MediaLibraryDialog: true },
      },
    })
    await flushPromises()

    const editorComp = wrapper.findComponent(RichTextEditor)
    editorComp.vm.insertImage(`/portal/public/media/${fileId}`, 'Foto kegiatan')
    await flushPromises()

    const latestHtml = emittedHtml[emittedHtml.length - 1] ?? ''
    expect(latestHtml).toContain(`src="/portal/public/media/${fileId}"`)
    expect(latestHtml).toContain('alt="Foto kegiatan"')

    const renderedImg = wrapper.find('.ProseMirror img')
    expect(renderedImg.exists()).toBe(true)
    expect(renderedImg.attributes('src')).toBe(
      'https://s3.local/presigned-inline',
    )
    expect(renderedImg.attributes('alt')).toBe('Foto kegiatan')

    wrapper.unmount()
  })

  it('refreshes existing PortalImage NodeViews asynchronously when media library resolves after mount', async () => {
    const fileId = '223e4567-e89b-12d3-a456-426614174000'
    let resolveLibrary!: (
      items: Awaited<ReturnType<typeof mediaApi.listLibrary>>,
    ) => void
    vi.mocked(mediaApi.listLibrary).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveLibrary = resolve
        }),
    )

    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(
      makeTestUser(['portal-posts.read', 'portal-posts.update']),
    )
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const Host = defineComponent({
      render: () =>
        h(TooltipProvider, null, () =>
          h(RichTextEditor, {
            modelValue: `<p><img src="/portal/public/media/${fileId}" alt="Draf lama" /></p>`,
          }),
        ),
    })

    const wrapper = mount(Host, {
      global: {
        plugins: [pinia, [VueQueryPlugin, { queryClient }]],
        stubs: { MediaLibraryDialog: true },
      },
    })
    await flushPromises()

    expect(wrapper.get('.ProseMirror img').attributes('src')).toBe(
      `/portal/public/media/${fileId}`,
    )

    resolveLibrary([
      {
        id: fileId,
        filename: 'draf.webp',
        originalName: 'draf.webp',
        mimeType: 'image/webp',
        sizeBytes: 1024,
        publicUrl: `/portal/public/media/${fileId}`,
        previewUrl: 'https://s3.local/presigned-async-draft',
        createdAt: '2026-12-12T00:00:00Z',
      },
    ])
    await flushPromises()

    expect(wrapper.get('.ProseMirror img').attributes('src')).toBe(
      'https://s3.local/presigned-async-draft',
    )
    wrapper.unmount()
  })

  it('asks for the address of a link in a dialog and removes it when empty', async () => {
    const pinia = createPinia()
    setActivePinia(pinia)
    useAuthStore().setUser(makeTestUser(['portal-posts.update']))
    const emittedHtml: string[] = []
    const Host = defineComponent({
      render: () =>
        h(TooltipProvider, null, () =>
          h(RichTextEditor, {
            modelValue: '<p><a href="https://lama.sch.id">Situs</a></p>',
            'onUpdate:modelValue': (val: string) => emittedHtml.push(val),
          }),
        ),
    })
    const wrapper = mount(Host, {
      attachTo: document.body,
      global: {
        plugins: [pinia, [VueQueryPlugin, { queryClient: new QueryClient() }]],
        stubs: { MediaLibraryDialog: true },
      },
    })
    await flushPromises()

    const area = new DOMRect()
    Object.assign(Range.prototype, {
      getClientRects: () => [area],
      getBoundingClientRect: () => area,
    })

    async function saveAddress(before: string, after: string) {
      wrapper.findComponent(RichTextToolbar).vm.$emit('openLink')
      await flushPromises()
      const input = document.querySelector<HTMLInputElement>(
        '[role="dialog"] input',
      )
      if (!input) throw new Error('the link dialog has no input')
      expect(input.value).toBe(before)
      input.value = after
      input.dispatchEvent(new Event('input', { bubbles: true }))
      await flushPromises()
      input.closest('form')?.requestSubmit()
      await vi.waitFor(() => {
        expect(document.querySelector('[role="dialog"]')).toBeNull()
      })
    }

    await saveAddress('https://lama.sch.id', 'https://baru.sch.id')
    expect(emittedHtml.at(-1)).toContain('href="https://baru.sch.id"')
    await saveAddress('https://baru.sch.id', '')
    expect(emittedHtml.at(-1)).not.toContain('<a')
    wrapper.unmount()
  })
})
