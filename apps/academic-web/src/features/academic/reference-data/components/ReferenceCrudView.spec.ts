// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { FloatingField } from '@mts241alikhlash/ui/form'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import type { ReferenceCrudConfig, ReferenceRecord } from '../types'
import ReferenceCrudView from './ReferenceCrudView.vue'

interface SampleItem extends ReferenceRecord {
  id: string
  code: string
  name: string
  sortOrder: number
  isActive: boolean
}

const DIALOG_STUBS = {
  Dialog: {
    props: ['open'],
    template: '<div v-if="open" data-testid="dialog"><slot /></div>',
  },
  DialogContent: { template: '<div><slot /></div>' },
  DialogHeader: { template: '<div><slot /></div>' },
  DialogTitle: { template: '<h3><slot /></h3>' },
  DialogDescription: { template: '<p><slot /></p>' },
  DialogBody: { template: '<div><slot /></div>' },
  DialogFooter: { template: '<div><slot /></div>' },
}

function mountCrud(config: ReferenceCrudConfig<SampleItem>) {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
      mutations: { retry: false },
    },
  })

  const Host = defineComponent({
    components: { TooltipProvider, ReferenceCrudView },
    setup() {
      return { config }
    },
    template:
      '<TooltipProvider><ReferenceCrudView :config="config" /></TooltipProvider>',
  })

  return mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: DIALOG_STUBS,
    },
  })
}

function createBaseConfig(
  overrides: Partial<ReferenceCrudConfig<SampleItem>> = {},
): ReferenceCrudConfig<SampleItem> {
  return {
    queryKey: ['academic', 'sample-reference'],
    entityLabel: { singular: 'Data Contoh', plural: 'Data Contoh' },
    permissions: {
      canCreate: true,
      canUpdate: true,
      canDelete: true,
    },
    fields: [
      {
        key: 'code',
        kind: 'text',
        label: 'Kode',
        required: true,
        readOnlyOnEdit: true,
      },
      {
        key: 'name',
        kind: 'text',
        label: 'Nama',
        required: true,
        maxLength: 50,
      },
      {
        key: 'sortOrder',
        kind: 'number',
        label: 'Urutan',
        min: 0,
        default: 0,
      },
      {
        key: 'isActive',
        kind: 'boolean',
        label: 'Status',
        default: true,
      },
    ],
    list: vi.fn<() => Promise<SampleItem[]>>().mockResolvedValue([
      {
        id: 'row-1',
        code: 'A1',
        name: 'Item Pertama',
        sortOrder: 1,
        isActive: true,
      },
      {
        id: 'row-2',
        code: 'B2',
        name: 'Item Kedua',
        sortOrder: 2,
        isActive: false,
      },
    ]),
    create: vi.fn().mockResolvedValue({
      id: 'row-3',
      code: 'C3',
      name: 'Item Baru',
      sortOrder: 3,
      isActive: true,
    }),
    update: vi.fn().mockResolvedValue({
      id: 'row-1',
      code: 'A1',
      name: 'Item Diubah',
      sortOrder: 1,
      isActive: true,
    }),
    remove: vi.fn().mockResolvedValue(undefined),
    toCreatePayload: (values) => values,
    toUpdatePayload: (values) => values,
    ...overrides,
  }
}

describe('ReferenceCrudView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('renders fetched rows and creates and updates via FloatingField form dialog', async () => {
    const config = createBaseConfig()
    const wrapper = mountCrud(config)
    await flushPromises()

    expect(wrapper.text()).toContain('Data Contoh')
    expect(wrapper.text()).toContain('Item Pertama')
    expect(wrapper.text()).toContain('Aktif')
    expect(wrapper.text()).toContain('Tidak Aktif')

    await wrapper.get('[data-testid="reference-add-button"]').trigger('click')
    await flushPromises()

    expect(wrapper.findAllComponents(FloatingField)).toHaveLength(3)

    const createInputs = wrapper.findAll('form input')
    await createInputs[0].setValue('C3')
    await createInputs[1].setValue('Item Baru')
    await createInputs[2].setValue('3')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(config.create).toHaveBeenCalledWith({
      code: 'C3',
      name: 'Item Baru',
      sortOrder: 3,
      isActive: true,
    })

    const actionCells = wrapper.get('table').findAllComponents(ActionCell)
    expect(actionCells).toHaveLength(2)
    actionCells[0]!.vm.$emit('edit')
    await flushPromises()

    const editInputs = wrapper.findAll('form input')
    expect(editInputs[0].attributes('disabled')).toBeDefined()
    await editInputs[1].setValue('Item Diubah')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(config.update).toHaveBeenCalledWith('row-1', {
      name: 'Item Diubah',
      sortOrder: 1,
      isActive: true,
    })
  })

  it('shows the label of a fixed choice in the table and asks for it in the form', async () => {
    const config = createBaseConfig({
      fields: [
        { key: 'name', kind: 'text', label: 'Nama', required: true },
        {
          key: 'code',
          kind: 'text',
          label: 'Paruh Tahun',
          required: true,
          options: [
            { value: 'A1', label: 'Pertama' },
            { value: 'B2', label: 'Kedua' },
          ],
        },
      ],
    })
    const wrapper = mountCrud(config)
    await flushPromises()

    expect(wrapper.get('table').text()).toContain('Pertama')
    expect(wrapper.get('table').text()).not.toContain('A1')

    await wrapper.get('[data-testid="reference-add-button"]').trigger('click')
    await flushPromises()
    await wrapper.get('form input').setValue('Baru')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(config.create).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Paruh Tahun wajib diisi.')
  })

  it('deletes via ActionCell AlertDialog callbacks without calling window.confirm', async () => {
    const confirmMock = vi.fn()
    vi.stubGlobal('confirm', confirmMock)
    const config = createBaseConfig()
    const wrapper = mountCrud(config)
    await flushPromises()

    const closeAlert = vi.fn()
    const setLoading = vi.fn()
    const actionCell = wrapper.get('table').getComponent(ActionCell)
    actionCell.vm.$emit('delete', { closeAlert, setLoading })
    await flushPromises()

    expect(confirmMock).not.toHaveBeenCalled()
    expect(config.remove).toHaveBeenCalledWith('row-1')
    expect(setLoading).toHaveBeenNthCalledWith(1, true)
    expect(setLoading).toHaveBeenLastCalledWith(false)
    expect(closeAlert).toHaveBeenCalledTimes(1)
  })

  it('keeps AlertDialog open and resets loading when delete rejects', async () => {
    const config = createBaseConfig({
      remove: vi.fn().mockRejectedValueOnce(new Error('Data masih digunakan')),
    })
    const wrapper = mountCrud(config)
    await flushPromises()

    const closeAlert = vi.fn()
    const setLoading = vi.fn()
    const actionCell = wrapper.get('table').getComponent(ActionCell)
    actionCell.vm.$emit('delete', { closeAlert, setLoading })
    await flushPromises()

    expect(setLoading).toHaveBeenNthCalledWith(1, true)
    expect(setLoading).toHaveBeenLastCalledWith(false)
    expect(closeAlert).not.toHaveBeenCalled()
  })

  it('hides create and action controls based on permissions', async () => {
    const readOnlyConfig = createBaseConfig({
      permissions: {
        canCreate: false,
        canUpdate: false,
        canDelete: false,
      },
    })
    const readOnlyWrapper = mountCrud(readOnlyConfig)
    await flushPromises()

    expect(
      readOnlyWrapper.find('[data-testid="reference-add-button"]').exists(),
    ).toBe(false)
    expect(
      readOnlyWrapper.get('table').findAllComponents(ActionCell),
    ).toHaveLength(0)

    const updateOnlyConfig = createBaseConfig({
      permissions: {
        canCreate: false,
        canUpdate: true,
        canDelete: false,
      },
    })
    const updateOnlyWrapper = mountCrud(updateOnlyConfig)
    await flushPromises()

    const actionCell = updateOnlyWrapper.get('table').getComponent(ActionCell)
    expect(actionCell.props('hideEdit')).toBe(false)
    expect(actionCell.props('hideDelete')).toBe(true)
  })

  it('shows destructive error alert with retry action when list fails', async () => {
    const listMock = vi
      .fn<() => Promise<SampleItem[]>>()
      .mockRejectedValueOnce(new Error('Gagal jaringan'))
      .mockResolvedValueOnce([
        {
          id: 'row-1',
          code: 'A1',
          name: 'Pulih',
          sortOrder: 1,
          isActive: true,
        },
      ])

    const wrapper = mountCrud(createBaseConfig({ list: listMock }))
    await flushPromises()

    expect(wrapper.get('[role="alert"]').text()).toContain('belum bisa dimuat')
    const retryButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Coba lagi'))
    expect(retryButton).toBeDefined()
    await retryButton!.trigger('click')
    await flushPromises()

    expect(listMock).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('Pulih')
  })
})
