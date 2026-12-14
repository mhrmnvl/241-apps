// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { accountsApi } from '../api/accountsApi'
import { fundsApi } from '../api/fundsApi'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import FundsView from './FundsView.vue'

vi.mock('../api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
    createFund: vi.fn(),
    updateFund: vi.fn(),
    setFundStatus: vi.fn(),
    removeFund: vi.fn(),
    listCategories: vi.fn(),
    createCategory: vi.fn(),
    updateCategory: vi.fn(),
    setCategoryStatus: vi.fn(),
  },
}))

vi.mock('../api/accountsApi', () => ({
  accountsApi: {
    listAccounts: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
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
const comboboxStub = defineComponent({
  name: 'AppComboboxStub',
  props: {
    modelValue: String,
    options: Array,
    disabled: Boolean,
    placeholder: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  AlertDialog: dialogStub,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  AppCombobox: comboboxStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleFunds = [
  {
    id: 'fund-spp',
    code: 'SPP',
    name: 'Dana SPP',
    restriction: 'UNRESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: 'Operasional harian',
    isSystem: false,
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
    cashBalance: 1200000,
  },
  {
    id: 'fund-tab',
    code: 'TABUNGAN',
    name: 'Tabungan Santri',
    restriction: 'RESTRICTED' as const,
    kind: 'SAVINGS' as const,
    description: 'Dana sistem tabungan',
    isSystem: true,
    isActive: true,
    sortOrder: 2,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
    cashBalance: 500000,
  },
]

const sampleAccounts = [
  {
    id: 'coa-rev',
    code: '4101',
    name: 'Pendapatan SPP',
    type: 'REVENUE' as const,
    normalBalance: 'CREDIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
  {
    id: 'coa-exp',
    code: '5101',
    name: 'Beban ATK',
    type: 'EXPENSE' as const,
    normalBalance: 'DEBIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
]

function mountFunds() {
  return mount(FundsView, {
    global: {
      plugins: [
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
      stubs,
    },
  })
}

describe('FundsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
    vi.mocked(accountsApi.listAccounts).mockResolvedValue(sampleAccounts)
    vi.mocked(fundsApi.listCategories).mockResolvedValue([
      {
        id: 'cat-1',
        fundId: 'fund-spp',
        code: 'UANG_SPP',
        name: 'Uang SPP Bulanan',
        direction: 'INFLOW',
        scope: 'GENERAL',
        coaAccountId: 'coa-rev',
        isActive: true,
        createdAt: '2026-01-01T00:00:00.000Z',
        updatedAt: '2026-01-01T00:00:00.000Z',
      },
    ])
  })

  it('lists funds, protects TABUNGAN system fund from deletion, and creates only OPERATIONAL funds', async () => {
    vi.mocked(fundsApi.createFund).mockResolvedValue({
      ...sampleFunds[0],
      id: 'fund-new',
      code: 'EKSTRA',
      name: 'Dana Ekstra',
    })
    const wrapper = mountFunds()
    await flushPromises()

    expect(wrapper.text()).toContain('Dana SPP')
    expect(wrapper.text()).toContain('Tabungan Santri')
    expect(wrapper.text()).toContain('Terikat')

    const actionCells = wrapper.findAllComponents(ActionCell)
    const tabCell = actionCells.find(
      (cell) => cell.attributes('data-fund-code') === 'TABUNGAN',
    )
    const sppCell = actionCells.find(
      (cell) => cell.attributes('data-fund-code') === 'SPP',
    )
    expect(tabCell).toBeDefined()
    expect(sppCell).toBeDefined()
    expect(tabCell!.props('hideDelete')).toBe(true)
    const tabItems = tabCell!.props('items') as { label: string }[]
    expect(tabItems.map((item) => item.label)).toEqual(['Tambah Kategori'])
    expect(sppCell!.props('hideDelete')).toBe(false)

    await wrapper.get('[data-testid="add-fund-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="fund-form-dialog"]')
    expect(dialog.text()).not.toContain('Tabungan (SAVINGS)')

    await dialog.get('input[name="code"]').setValue('EKSTRA')
    await dialog.get('input[name="name"]').setValue('Dana Ekstra')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(fundsApi.createFund).toHaveBeenCalledWith(
      expect.objectContaining({
        code: 'EKSTRA',
        name: 'Dana Ekstra',
        kind: 'OPERATIONAL',
      }),
    )
    wrapper.unmount()
  })

  it('renders single main card with expandable fund rows, collapses/expands categories, and filters category COA options by direction', async () => {
    const wrapper = mountFunds()
    await flushPromises()

    expect(wrapper.findAll('[data-slot="card"]')).toHaveLength(1)
    expect(wrapper.find('[data-slot="card"] [data-slot="card"]').exists()).toBe(
      false,
    )
    const findNameSpan = (label: string) =>
      wrapper.findAll('span').find((node) => node.text() === label)

    expect(
      wrapper.find('[data-testid="fund-categories-expanded"]').exists(),
    ).toBe(false)
    const expandButton = wrapper.get('[data-testid="expand-fund-SPP"]')
    expect(expandButton.attributes('aria-expanded')).toBe('false')
    expect(expandButton.element.closest('td')?.style.width).toBe('40px')
    expect(findNameSpan('Dana SPP')?.classes()).not.toContain('text-primary')

    await expandButton.trigger('click')
    await flushPromises()

    const expandedBox = wrapper.get('[data-testid="fund-categories-expanded"]')
    expect(expandedBox.classes()).toContain('pl-8')
    expect(expandedBox.text()).not.toContain('Kategori Pos:')
    expect(
      expandedBox.find('[data-testid="add-category-button"]').exists(),
    ).toBe(false)
    expect(expandButton.attributes('aria-expanded')).toBe('true')
    expect(fundsApi.listCategories).toHaveBeenCalledWith('fund-spp')
    expect(wrapper.text()).toContain('Uang SPP Bulanan')

    expect(findNameSpan('Dana SPP')?.classes()).toContain('text-primary')
    expect(findNameSpan('Tabungan Santri')?.classes()).not.toContain(
      'text-primary',
    )

    await wrapper.get('[data-testid="expand-fund-SPP"]').trigger('click')
    await flushPromises()
    expect(
      wrapper.find('[data-testid="fund-categories-expanded"]').exists(),
    ).toBe(false)
    expect(
      wrapper
        .get('[data-testid="expand-fund-SPP"]')
        .attributes('aria-expanded'),
    ).toBe('false')
    expect(findNameSpan('Dana SPP')?.classes()).not.toContain('text-primary')

    await wrapper.get('[data-testid="expand-fund-TABUNGAN"]').trigger('click')
    await flushPromises()

    expect(fundsApi.listCategories).toHaveBeenCalledWith('fund-tab')
    expect(
      wrapper.find('[data-testid="fund-categories-expanded"]').exists(),
    ).toBe(true)
    expect(findNameSpan('Tabungan Santri')?.classes()).toContain('text-primary')
    expect(findNameSpan('Dana SPP')?.classes()).not.toContain('text-primary')

    const tabCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-fund-code') === 'TABUNGAN')
    const addCategoryItem = (
      tabCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label === 'Tambah Kategori')
    expect(addCategoryItem).toBeDefined()
    addCategoryItem!.onClick()
    await flushPromises()

    const catDialog = wrapper.get('[data-testid="category-form-dialog"]')
    const coaSelect = catDialog.get('select')
    expect(coaSelect.text()).toContain('4101 - Pendapatan SPP')
    expect(coaSelect.text()).not.toContain('5101 - Beban ATK')

    const directionSelect = catDialog.findComponent({ name: 'SelectStub' })
    directionSelect.vm.$emit('update:modelValue', 'OUTFLOW')
    await flushPromises()

    expect(coaSelect.text()).toContain('5101 - Beban ATK')
    expect(coaSelect.text()).not.toContain('4101 - Pendapatan SPP')
    wrapper.unmount()
  })

  it('locks TABUNGAN structural fields on edit and clears incompatible category COA when direction changes', async () => {
    const wrapper = mountFunds()
    await flushPromises()

    const tabCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-fund-code') === 'TABUNGAN')
    expect(tabCell).toBeDefined()

    tabCell!.vm.$emit('edit')
    await flushPromises()

    const fundDialog = wrapper.get('[data-testid="fund-form-dialog"]')
    expect(
      (fundDialog.get('input[name="code"]').element as HTMLInputElement)
        .disabled,
    ).toBe(true)
    expect(
      fundDialog
        .findComponent({ name: 'SelectStub' })
        .attributes('data-disabled'),
    ).toBe('true')
    expect(
      (fundDialog.get('input[name="name"]').element as HTMLInputElement)
        .disabled,
    ).toBe(false)

    await fundDialog
      .findAll('button')
      .find((btn) => btn.text().includes('Batal'))!
      .trigger('click')
    await flushPromises()

    const sppCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-fund-code') === 'SPP')
    const addCategoryItem = (
      sppCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label === 'Tambah Kategori')
    expect(addCategoryItem).toBeDefined()
    addCategoryItem!.onClick()
    await flushPromises()

    const catDialog = wrapper.get('[data-testid="category-form-dialog"]')
    const coaSelect = catDialog.get('select')
    await coaSelect.setValue('coa-rev')
    await flushPromises()
    expect((coaSelect.element as HTMLSelectElement).value).toBe('coa-rev')

    const directionSelect = catDialog.findComponent({ name: 'SelectStub' })
    directionSelect.vm.$emit('update:modelValue', 'OUTFLOW')
    await flushPromises()

    expect((coaSelect.element as HTMLSelectElement).value).toBe('')
    wrapper.unmount()
  })

  it('preserves editing category coaAccountId when accounts populate after CategoryFormDialog opens', async () => {
    const dialogWrapper = mount(CategoryFormDialog, {
      props: {
        open: true,
        fundId: 'fund-spp',
        accounts: [],
        editing: {
          id: 'cat-out',
          fundId: 'fund-spp',
          code: 'ATK',
          name: 'Belanja ATK',
          direction: 'OUTFLOW',
          scope: 'GENERAL',
          coaAccountId: 'coa-exp',
          isActive: true,
          createdAt: '2026-01-01T00:00:00.000Z',
          updatedAt: '2026-01-01T00:00:00.000Z',
        },
      },
      global: { stubs },
    })
    await flushPromises()

    await dialogWrapper.setProps({ accounts: sampleAccounts })
    await flushPromises()

    const coaSelect = dialogWrapper.get('select')
    expect((coaSelect.element as HTMLSelectElement).value).toBe('coa-exp')
    dialogWrapper.unmount()
  })
})
