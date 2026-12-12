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
import RichTextEditor from './RichTextEditor.vue'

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
})
