// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { pageOf } from '@/features/finance/shared/testing/pageOf'
import { feeConfigsApi } from '../api/feeConfigsApi'
import FeeConfigsView from './FeeConfigsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/feeConfigsApi', () => ({
  feeConfigsApi: {
    listFeeTypes: vi.fn(),
    createFeeType: vi.fn(),
    updateFeeType: vi.fn(),
    listFeePackages: vi.fn(),
    createFeePackage: vi.fn(),
    updateFeePackage: vi.fn(),
    listConcessions: vi.fn(),
    createConcession: vi.fn(),
    updateConcession: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
    listCategories: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listAccounts: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    listAcademicYears: vi.fn(),
    listSemesters: vi.fn(),
    listGrades: vi.fn(),
    listClassrooms: vi.fn(),
    searchStudents: vi.fn(),
    searchApplicants: vi.fn(),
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
  template:
    '<select :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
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
    id: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :id="id" :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})
const dateInputStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :disabled="disabled" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const numberInputStub = defineComponent({
  props: {
    modelValue: [Number, String],
    disabled: Boolean,
    prefix: String,
    suffix: String,
    thousands: Boolean,
    numeric: Boolean,
  },
  emits: ['update:modelValue'],
  template:
    '<input type="number" :disabled="disabled" :value="modelValue ?? 0" @input="$emit(\'update:modelValue\', Number($event.target.value))" />',
})
const switchStub = defineComponent({
  props: { modelValue: Boolean, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="checkbox" :id="id" :checked="modelValue" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.checked)" />',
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
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  FormattedNumberInput: numberInputStub,
  Switch: switchStub,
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
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 1000000,
  },
  {
    id: 'fund-ppdb',
    code: 'PPDB',
    name: 'Dana PPDB',
    restriction: 'UNRESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 2,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 2000000,
  },
  {
    id: 'fund-tab',
    code: 'TABUNGAN',
    name: 'Tabungan Santri',
    restriction: 'RESTRICTED' as const,
    kind: 'SAVINGS' as const,
    description: null,
    isSystem: true,
    isActive: true,
    sortOrder: 3,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 500000,
  },
]

const sampleCategories = [
  {
    id: 'cat-in',
    fundId: 'fund-spp',
    code: 'UANG_SPP',
    name: 'Iuran SPP',
    direction: 'INFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-4101',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'cat-ppdb',
    fundId: 'fund-ppdb',
    code: 'UANG_PPDB',
    name: 'Biaya Masuk PPDB',
    direction: 'INFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-4101',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'cat-out',
    fundId: 'fund-spp',
    code: 'ATK',
    name: 'Pembelian ATK',
    direction: 'OUTFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-5101',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleAccounts = [
  {
    id: 'coa-1121',
    code: '1121',
    name: 'Piutang Santri',
    type: 'ASSET' as const,
    normalBalance: 'DEBIT' as const,
    restriction: null,
    parentId: null,
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'coa-4101',
    code: '4101',
    name: 'Pendapatan SPP',
    type: 'REVENUE' as const,
    normalBalance: 'CREDIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'coa-5101',
    code: '5101',
    name: 'Beban ATK',
    type: 'EXPENSE' as const,
    normalBalance: 'DEBIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleFeeTypes = [
  {
    id: 'ft-spp',
    code: 'SPP_MTS',
    name: 'SPP Bulanan MTs',
    fundId: 'fund-spp',
    categoryId: 'cat-in',
    receivableCoaId: 'coa-1121',
    revenueCoaId: 'coa-4101',
    billingCycle: 'MONTHLY' as const,
    defaultAmount: 150000,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'ft-seragam',
    code: 'SERAGAM_PPDB',
    name: 'Seragam Santri Baru',
    fundId: 'fund-ppdb',
    categoryId: 'cat-ppdb',
    receivableCoaId: 'coa-1121',
    revenueCoaId: 'coa-4101',
    billingCycle: 'ONE_TIME' as const,
    defaultAmount: 350000,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleFeePackages = [
  {
    id: 'pkg-ppdb',
    code: 'PAKET_PPDB_2026',
    name: 'Paket Daftar Ulang PPDB',
    description: 'Paket masuk santri baru',
    maxInstallmentSemesters: 4,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    items: [
      {
        id: 'pki-1',
        feePackageId: 'pkg-ppdb',
        feeTypeId: 'ft-seragam',
        amount: 350000,
        sortOrder: 0,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ],
  },
]

const sampleConcessions = [
  {
    id: 'conc-1',
    userId: 'user-stu-1',
    feeTypeId: 'ft-spp',
    discountType: 'PERCENTAGE' as const,
    discountValue: 50,
    effectiveFrom: '2026-12-01T00:00:00.000Z',
    effectiveTo: null,
    reason: 'Anak Guru',
    isActive: true,
    approvedBy: 'user-treasurer',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(FeeConfigsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('FeeConfigsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'finance-fee-configs.read',
      'finance-fee-configs.manage',
      'finance-reports.read',
    ]
    vi.mocked(feeConfigsApi.listFeeTypes).mockResolvedValue(sampleFeeTypes)
    vi.mocked(feeConfigsApi.listFeePackages).mockResolvedValue(
      sampleFeePackages,
    )
    vi.mocked(feeConfigsApi.listConcessions).mockResolvedValue(
      sampleConcessions,
    )
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
    vi.mocked(fundsApi.listCategories).mockImplementation((fundId) =>
      Promise.resolve(sampleCategories.filter((cat) => cat.fundId === fundId)),
    )
    vi.mocked(accountsApi.listAccounts).mockResolvedValue(sampleAccounts)
    vi.mocked(referencesApi.searchStudents).mockResolvedValue(
      pageOf([
        {
          id: 'stu-1',
          userId: 'user-stu-1',
          nis: '241001',
          nisn: '001',
          status: 'ACTIVE',
          gradeId: 'g-7',
          gradeName: 'Kelas VII',
          fullName: 'Ahmad Zaki',
        },
      ]),
    )
    vi.mocked(referencesApi.searchApplicants).mockResolvedValue(
      pageOf([
        {
          id: 'app-1',
          userId: 'user-app-1',
          registrationNumber: 'PSB-2026-001',
          fullName: 'Bilal Hakim',
          status: 'ACCEPTED',
          waveId: 'w-1',
          waveName: 'Gelombang 1',
          targetGradeId: 'g-7',
        },
      ]),
    )
  })

  it('excludes SAVINGS funds and OUTFLOW categories and filters ASSET/REVENUE COAs when creating a fee type', async () => {
    vi.mocked(feeConfigsApi.createFeeType).mockResolvedValue({
      ...sampleFeeTypes[0],
      id: 'ft-new',
      code: 'ASRAMA',
      name: 'Uang Asrama',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Jenis Biaya')
    expect(wrapper.text()).toContain('Paket Biaya PPDB')
    expect(wrapper.text()).toContain('Keringanan Santri')
    expect(wrapper.text()).toContain('SPP Bulanan MTs')

    await wrapper.get('[data-testid="add-fee-type-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="fee-type-form-dialog"]')
    const fundSelect = dialog.get('[data-testid="fee-type-fund-select"]')
    expect(fundSelect.text()).toContain('Dana SPP')
    expect(fundSelect.text()).not.toContain('Tabungan Santri')

    const recCoaSelect = dialog.get(
      '[data-testid="fee-type-receivable-coa-select"]',
    )
    expect(recCoaSelect.text()).toContain('1121 - Piutang Santri')
    expect(recCoaSelect.text()).not.toContain('4101 - Pendapatan SPP')
    expect(recCoaSelect.text()).not.toContain('5101 - Beban ATK')

    const revCoaSelect = dialog.get(
      '[data-testid="fee-type-revenue-coa-select"]',
    )
    expect(revCoaSelect.text()).toContain('4101 - Pendapatan SPP')
    expect(revCoaSelect.text()).not.toContain('1121 - Piutang Santri')
    expect(revCoaSelect.text()).not.toContain('5101 - Beban ATK')

    await dialog.get('input[name="code"]').setValue('ASRAMA')
    await dialog.get('input[name="name"]').setValue('Uang Asrama')
    await fundSelect.setValue('fund-spp')
    await flushPromises()

    const catSelect = dialog.get('[data-testid="fee-type-category-select"]')
    expect(catSelect.text()).toContain('Iuran SPP')
    expect(catSelect.text()).not.toContain('Pembelian ATK')

    await catSelect.setValue('cat-in')
    await recCoaSelect.setValue('coa-1121')
    await revCoaSelect.setValue('coa-4101')
    await dialog.get('[data-testid="fee-type-amount-input"]').setValue('200000')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(feeConfigsApi.createFeeType).toHaveBeenCalledWith(
      expect.objectContaining({
        code: 'ASRAMA',
        name: 'Uang Asrama',
        fundId: 'fund-spp',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4101',
        defaultAmount: 200000,
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'fee-configs'],
    })
    wrapper.unmount()
  })

  it('validates duplicate fee types, maxInstallmentSemesters >= 1, and live total on FeePackageFormDialog', async () => {
    vi.mocked(feeConfigsApi.createFeePackage).mockResolvedValue({
      ...sampleFeePackages[0],
      id: 'pkg-new',
    })

    const { wrapper } = mountView()
    await flushPromises()

    const pkgTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Paket Biaya PPDB'))
    await pkgTab!.trigger('mousedown')
    await flushPromises()

    expect(wrapper.text()).toContain('Paket Daftar Ulang PPDB')
    expect(wrapper.text()).toContain('4 semester')

    await wrapper.get('[data-testid="add-fee-package-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="fee-package-form-dialog"]')
    await dialog.get('input[name="code"]').setValue('PAKET_MASUK')
    await dialog.get('input[name="name"]').setValue('Paket Santri Baru')
    await dialog
      .get('[data-testid="fee-package-max-semesters-input"]')
      .setValue('0')
    await dialog
      .get('[data-testid="package-item-fee-type-0"]')
      .setValue('ft-spp')
    await dialog.get('[data-testid="package-item-amount-0"]').setValue('150000')

    await dialog.get('[data-testid="add-package-item-button"]').trigger('click')
    await flushPromises()
    await dialog
      .get('[data-testid="package-item-fee-type-1"]')
      .setValue('ft-spp')
    await dialog.get('[data-testid="package-item-amount-1"]').setValue('350000')

    expect(dialog.get('[data-testid="fee-package-total"]').text()).toContain(
      '500.000',
    )

    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(feeConfigsApi.createFeePackage).not.toHaveBeenCalled()

    await dialog
      .get('[data-testid="fee-package-max-semesters-input"]')
      .setValue('3')
    await dialog
      .get('[data-testid="package-item-fee-type-1"]')
      .setValue('ft-seragam')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(feeConfigsApi.createFeePackage).toHaveBeenCalledWith(
      expect.objectContaining({
        code: 'PAKET_MASUK',
        name: 'Paket Santri Baru',
        maxInstallmentSemesters: 3,
        items: [
          expect.objectContaining({ feeTypeId: 'ft-spp', amount: 150000 }),
          expect.objectContaining({ feeTypeId: 'ft-seragam', amount: 350000 }),
        ],
      }),
    )
    wrapper.unmount()
  })

  it('resolves student and applicant names in concessions and validates percentage <= 100 and reason', async () => {
    vi.mocked(feeConfigsApi.createConcession).mockResolvedValue({
      ...sampleConcessions[0],
      id: 'conc-new',
    })

    const { wrapper } = mountView()
    await flushPromises()

    const concTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Keringanan Santri'))
    await concTab!.trigger('mousedown')
    await flushPromises()

    expect(wrapper.text()).toContain('Ahmad Zaki')
    expect(wrapper.text()).toContain('Anak Guru')

    const editCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-concession-id') === 'conc-1')
    expect(editCell).toBeDefined()

    await wrapper.get('[data-testid="add-concession-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="concession-form-dialog"]')
    await dialog
      .get('[data-testid="concession-payer-applicant"]')
      .trigger('click')
    await flushPromises()

    const userSelect = dialog.get('[data-testid="concession-user-select"]')
    expect(userSelect.text()).toContain('Bilal Hakim')
    expect(userSelect.text()).not.toContain('Ahmad Zaki')

    await userSelect.setValue('user-app-1')
    await dialog
      .get('[data-testid="concession-fee-type-select"]')
      .setValue('ft-spp')
    await dialog
      .get('[data-testid="concession-discount-value-input"]')
      .setValue('150')
    await dialog
      .get('[data-testid="concession-effective-from-input"]')
      .setValue('2026-12-01')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(feeConfigsApi.createConcession).not.toHaveBeenCalled()

    await dialog
      .get('[data-testid="concession-discount-value-input"]')
      .setValue('25')
    await dialog.get('textarea[name="reason"]').setValue('Beasiswa Tahfidz')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(feeConfigsApi.createConcession).toHaveBeenCalledWith(
      expect.objectContaining({
        userId: 'user-app-1',
        feeTypeId: 'ft-spp',
        discountType: 'PERCENTAGE',
        discountValue: 25,
        effectiveFrom: '2026-12-01',
        reason: 'Beasiswa Tahfidz',
      }),
    )
    wrapper.unmount()
  })

  it('preserves categoryId when editing two FeeTypes with different fundIds sequentially and clears categoryId only on user fund change', async () => {
    vi.mocked(feeConfigsApi.updateFeeType).mockResolvedValue(sampleFeeTypes[1])

    const { wrapper } = mountView()
    await flushPromises()

    const sppCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-fee-type-id') === 'ft-spp')
    expect(sppCell).toBeDefined()
    sppCell!.vm.$emit('edit')
    await flushPromises()

    const firstDialog = wrapper.get('[data-testid="fee-type-form-dialog"]')
    expect(
      (
        firstDialog.get('[data-testid="fee-type-category-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('cat-in')

    await firstDialog
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Batal')!
      .trigger('click')
    await flushPromises()

    const seragamCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-fee-type-id') === 'ft-seragam')
    expect(seragamCell).toBeDefined()
    seragamCell!.vm.$emit('edit')
    await flushPromises()

    const secondDialog = wrapper.get('[data-testid="fee-type-form-dialog"]')
    expect(
      (
        secondDialog.get('[data-testid="fee-type-category-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('cat-ppdb')

    await secondDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(feeConfigsApi.updateFeeType).toHaveBeenCalledWith(
      'ft-seragam',
      expect.objectContaining({
        fundId: 'fund-ppdb',
        categoryId: 'cat-ppdb',
      }),
    )

    seragamCell!.vm.$emit('edit')
    await flushPromises()
    const thirdDialog = wrapper.get('[data-testid="fee-type-form-dialog"]')
    await thirdDialog
      .get('[data-testid="fee-type-fund-select"]')
      .setValue('fund-spp')
    await flushPromises()
    expect(
      (
        thirdDialog.get('[data-testid="fee-type-category-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('')
    wrapper.unmount()
  })
})
