// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import correspondenceErrors from '@mts241alikhlash/web-shared/errors/correspondence.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { templatesService } from '../services/templatesService'
import TemplatesView from './TemplatesView.vue'

addErrorSentences(correspondenceErrors)

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
    hasAnyPermission: (...codes: string[]) =>
      codes.some((code) => held.codes.includes(code)),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

vi.mock('../services/templatesService', () => ({
  templatesService: {
    listCategories: vi.fn(),
    createCategory: vi.fn(),
    updateCategory: vi.fn(),
    deleteCategory: vi.fn(),
    setCategorySequence: vi.fn(),
    listTemplates: vi.fn(),
    getTemplate: vi.fn(),
    createTemplate: vi.fn(),
    updateTemplate: vi.fn(),
    deleteTemplate: vi.fn(),
    duplicateTemplate: vi.fn(),
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const selectStub = defineComponent({
  name: 'SelectStub',
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-disabled="disabled"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleCategories = [
  {
    id: '11111111-1111-4111-8111-111111111111',
    code: 'STug',
    name: 'Tugas',
    defaultLayout: 'FORMAL_LETTER' as const,
    numberPattern: null,
    sequencePadding: 3,
    description: 'Surat perintah tugas',
    isActive: true,
    sortOrder: 1,
    sequenceYear: 2026,
    lastNumber: 22,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
]

const sampleTemplates = [
  {
    id: '33333333-3333-4333-8333-333333333333',
    categoryId: '11111111-1111-4111-8111-111111111111',
    name: 'Surat Perintah Tugas',
    layoutType: 'FORMAL_LETTER' as const,
    entitySource: 'EMPLOYEE' as const,
    defaultSubject: 'Surat Perintah Tugas',
    defaultAttachmentLabel: '-',
    showRecipientBlock: false,
    defaultRecipientHtml: null,
    showBasmalah: false,
    showHijriDate: true,
    showClosingMotto: true,
    bodyHtml: '<p>{{nama_pegawai}}</p>',
    decreeSections: null,
    hasAppendix: false,
    appendixTitle: null,
    appendixHtml: null,
    isActive: true,
    createdById: null,
    updatedById: null,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
]

async function mountTemplatesView(initialUrl = '/templates') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/templates',
        name: 'correspondence-templates',
        component: TemplatesView,
      },
    ],
  })
  await router.push(initialUrl)
  await router.isReady()

  const wrapper = mount(TemplatesView, {
    global: {
      stubs,
      plugins: [
        router,
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
  await flushPromises()
  return { wrapper, router }
}

describe('TemplatesView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(templatesService.listCategories).mockResolvedValue(
      sampleCategories,
    )
    vi.mocked(templatesService.listTemplates).mockResolvedValue(sampleTemplates)
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('hides category and template mutation controls when lacking correspondence-categories.manage', async () => {
    held.codes = ['correspondence-categories.read']
    const { wrapper } = await mountTemplatesView()

    expect(wrapper.text()).toContain('STug')
    expect(wrapper.find('[data-testid="add-category-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.findAllComponents(ActionCell)).toHaveLength(0)

    await wrapper.get('[data-testid="tab-templates"]').trigger('mousedown')
    await flushPromises()

    expect(wrapper.text()).toContain('Surat Perintah Tugas')
    expect(wrapper.find('[data-testid="add-template-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.findAllComponents(ActionCell)).toHaveLength(0)
    wrapper.unmount()
  })

  it('syncs active tab with URL query via useQueryState', async () => {
    held.codes = ['correspondence-categories.read']
    const { wrapper, router } = await mountTemplatesView(
      '/templates?tab=templates',
    )

    expect(wrapper.text()).toContain('Surat Perintah Tugas')
    expect(router.currentRoute.value.query.tab).toBe('templates')

    await wrapper.get('[data-testid="tab-categories"]').trigger('mousedown')
    await flushPromises()
    expect(router.currentRoute.value.query.tab).toBeUndefined()

    await wrapper.get('[data-testid="tab-templates"]').trigger('mousedown')
    await flushPromises()
    expect(router.currentRoute.value.query.tab).toBe('templates')
    wrapper.unmount()
  })

  it('surfaces Indonesian 409 SEQUENCE_BELOW_USED message inside SequenceOffsetDialog', async () => {
    held.codes = [
      'correspondence-categories.read',
      'correspondence-categories.manage',
    ]
    vi.mocked(templatesService.setCategorySequence).mockRejectedValueOnce(
      new ServiceRequestError(409, {
        statusCode: 409,
        code: 'SEQUENCE_BELOW_USED',
        message: 'Sequence below used',
        data: { lastNumber: 5, maxUsed: 9 },
      }),
    )

    const { wrapper } = await mountTemplatesView()

    const actionCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-category-code') === 'STug')
    expect(actionCell).toBeDefined()

    const sequenceAction = actionCell!.props('items')?.[0]
    expect(sequenceAction).toBeDefined()
    sequenceAction!.onClick()
    await flushPromises()

    await wrapper
      .get('[data-testid="sequence-last-number-input"]')
      .setValue('5')
    await wrapper
      .get('[data-testid="sequence-offset-dialog"] form')
      .trigger('submit')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="sequence-offset-dialog"]')
    const alert = dialog.get('[role="alert"]')
    expect(alert.text()).toContain(
      'Nomor urut (5) tidak boleh lebih kecil dari nomor terpakai tertinggi (9).',
    )
    wrapper.unmount()
  })

  it('switches template editor between RichTextEditor and DecreeSectionsEditor when layout changes', async () => {
    held.codes = [
      'correspondence-categories.read',
      'correspondence-categories.manage',
    ]
    const { wrapper } = await mountTemplatesView('/templates?tab=templates')

    await wrapper.get('[data-testid="add-template-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="template-editor-dialog"]')
    expect(dialog.find('[aria-label="Isi Template Surat"]').exists()).toBe(true)
    expect(dialog.find('[data-testid="decree-add-decision"]').exists()).toBe(
      false,
    )

    const selects = dialog.findAllComponents(selectStub)
    expect(selects.length).toBeGreaterThanOrEqual(2)
    selects[1]!.vm.$emit('update:modelValue', 'DECREE')
    await flushPromises()

    expect(dialog.find('[data-testid="decree-add-decision"]').exists()).toBe(
      true,
    )
    expect(dialog.find('[aria-label="Isi Template Surat"]').exists()).toBe(
      false,
    )
    wrapper.unmount()
  })

  it('creates a new category through CategoryFormDialog and duplicates a template', async () => {
    held.codes = [
      'correspondence-categories.read',
      'correspondence-categories.manage',
    ]
    const baseCategory = sampleCategories[0]
    const baseTemplate = sampleTemplates[0]
    expect(baseCategory).toBeDefined()
    expect(baseTemplate).toBeDefined()
    if (!baseCategory || !baseTemplate) return

    vi.mocked(templatesService.createCategory).mockResolvedValue({
      id: '22222222-2222-4222-8222-222222222222',
      code: 'SUnd',
      name: 'Undangan',
      defaultLayout: 'FORMAL_LETTER',
      numberPattern: null,
      sequencePadding: 3,
      description: null,
      isActive: true,
      sortOrder: 2,
      createdAt: '2026-01-01T00:00:00.000Z',
      updatedAt: '2026-01-01T00:00:00.000Z',
    })
    vi.mocked(templatesService.duplicateTemplate).mockResolvedValue({
      ...baseTemplate,
      id: '44444444-4444-4444-8444-444444444444',
      name: 'Surat Perintah Tugas (Salinan)',
    })

    const { wrapper } = await mountTemplatesView()

    await wrapper.get('[data-testid="add-category-button"]').trigger('click')
    await flushPromises()

    const categoryDialog = wrapper.get('[data-testid="category-form-dialog"]')
    await categoryDialog.get('input[name="code"]').setValue('SUnd')
    await categoryDialog.get('input[name="name"]').setValue('Undangan')
    await categoryDialog.get('form').trigger('submit')
    await flushPromises()

    expect(templatesService.createCategory).toHaveBeenCalledWith(
      expect.objectContaining({
        code: 'SUnd',
        name: 'Undangan',
        sequencePadding: 3,
        sortOrder: 0,
      }),
    )

    await wrapper.get('[data-testid="tab-templates"]').trigger('mousedown')
    await flushPromises()

    const actionCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-template-id') === baseTemplate.id)
    expect(actionCell).toBeDefined()

    const duplicateAction = actionCell!.props('items')?.[0]
    expect(duplicateAction).toBeDefined()
    duplicateAction!.onClick()
    await flushPromises()

    expect(templatesService.duplicateTemplate).toHaveBeenCalledWith(
      baseTemplate.id,
    )
    wrapper.unmount()
  })
})
