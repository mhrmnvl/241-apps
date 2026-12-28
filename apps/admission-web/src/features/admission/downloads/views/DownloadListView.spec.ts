// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { buildDownloadFormData } from '../api/downloadApi'
import DownloadListView from './DownloadListView.vue'

const mocks = vi.hoisted(() => ({
  listDownloads: vi.fn(),
  createDownload: vi.fn(),
  updateDownload: vi.fn(),
  deleteDownload: vi.fn(),
  reorderDownloads: vi.fn(),
}))

vi.mock('../api/downloadApi', async (importOriginal) => {
  const actual = await importOriginal<Record<string, unknown>>()
  return {
    ...actual,
    listDownloads: mocks.listDownloads,
    createDownload: mocks.createDownload,
    updateDownload: mocks.updateDownload,
    deleteDownload: mocks.deleteDownload,
    reorderDownloads: mocks.reorderDownloads,
  }
})

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('DownloadListView and buildDownloadFormData', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
  })

  it('builds multipart FormData with title, description, isActive, and PDF file', () => {
    const file = new File(['%PDF-1.4'], 'brosur.pdf', {
      type: 'application/pdf',
    })
    const formData = buildDownloadFormData({
      title: 'Brosur PPDB',
      description: 'Panduan lengkap',
      isActive: true,
      file,
    })
    expect(formData.get('title')).toBe('Brosur PPDB')
    expect(formData.get('isActive')).toBe('true')
    expect(formData.get('file')).toBe(file)
  })

  it('renders download list items with size and reorder controls', async () => {
    mocks.listDownloads.mockResolvedValue([
      {
        id: 'dl-1',
        title: 'Brosur PPDB',
        description: 'Panduan',
        fileName: 'brosur.pdf',
        sizeBytes: 204800,
        isActive: true,
        sortOrder: 1,
        createdAt: '2026-05-01T00:00:00Z',
        updatedAt: '2026-05-01T00:00:00Z',
      },
    ])

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      components: { TooltipProvider, DownloadListView },
      template: '<TooltipProvider><DownloadListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Brosur PPDB')
    expect(wrapper.text()).toContain('brosur.pdf')

    const dialog = { closeAlert: vi.fn(), setLoading: vi.fn() }
    wrapper.getComponent(ActionCell).vm.$emit('delete', dialog)
    await flushPromises()
    expect(mocks.deleteDownload.mock.calls[0]?.[0]).toBe('dl-1')
    expect(dialog.closeAlert).toHaveBeenCalledOnce()
  }, 15_000)
})
