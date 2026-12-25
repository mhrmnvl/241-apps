// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { billsApi } from '../../bills/api/billsApi'
import { feeConfigsApi } from '../../fee-configs/api/feeConfigsApi'
import { accountsApi } from '../../settings/api/accountsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { pageOf } from '@/features/finance/shared/testing/pageOf'
import { paymentsApi } from '../api/paymentsApi'
import PaymentFormView from './PaymentFormView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const routeQuery = vi.hoisted<{ current: Record<string, string> }>(() => ({
  current: {},
}))
const routerPush = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({
  useRoute: () => ({ query: routeQuery.current }),
  useRouter: () => ({ push: routerPush }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => held.codes.includes(code) }),
}))

vi.mock('../api/paymentsApi', () => ({
  paymentsApi: {
    list: vi.fn(),
    getReceipt: vi.fn(),
    create: vi.fn(),
    uploadProof: vi.fn(),
  },
}))

vi.mock('../../bills/api/billsApi', () => ({
  billsApi: {
    list: vi.fn(),
    issue: vi.fn(),
  },
}))

vi.mock('../../fee-configs/api/feeConfigsApi', () => ({
  feeConfigsApi: {
    listFeeTypes: vi.fn(),
    listFeePackages: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    searchStudents: vi.fn(),
    searchApplicants: vi.fn(),
    listAcademicYears: vi.fn(),
    listSemesters: vi.fn(),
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
    thousands: Boolean,
    numeric: Boolean,
  },
  emits: ['update:modelValue'],
  template:
    '<input type="number" :disabled="disabled" :value="modelValue ?? 0" @input="$emit(\'update:modelValue\', Number($event.target.value))" />',
})
const dropzoneStub = defineComponent({
  name: 'FileDropzoneStub',
  props: {
    fileName: String,
    clearable: Boolean,
    disabled: Boolean,
    invalid: Boolean,
    accept: String,
    hint: String,
  },
  emits: ['change', 'clear'],
  template:
    '<div><input type="file" :disabled="disabled" @change="$emit(\'change\', $event)" /><button v-if="clearable" type="button" data-testid="clear-dropzone" @click="$emit(\'clear\')">Hapus</button><span v-if="fileName">{{ fileName }}</span></div>',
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
  FileDropzone: dropzoneStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const samplePayableBills = [
  {
    id: 'bill-1',
    billNumber: 'INV-202612-0001',
    payerUserId: 'user-stu-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Zaki',
    payerCodeSnapshot: '241001',
    admissionApplicationId: null,
    studentId: 'stu-1',
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodYear: 2026,
    periodMonth: 12,
    issueDate: '2026-12-01T00:00:00.000Z',
    dueDate: '2026-12-10T00:00:00.000Z',
    isOpeningBalance: false,
    feePackageId: null,
    totalAmount: 150000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    paidAmount: 0,
    remainingAmount: 150000,
    scheduleStatus: 'RUNNING' as const,
    status: 'OPEN' as const,
    maxInstallmentSemesters: null,
    note: null,
    voidReason: null,
    issueJournalEntryId: 'je-b1',
    createdById: 'u-1',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    items: [
      {
        id: 'item-1',
        billId: 'bill-1',
        payerUserId: 'user-stu-1',
        feeTypeId: 'ft-spp',
        fundId: 'fund-spp',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4101',
        description: 'SPP Desember 2026',
        periodYear: 2026,
        periodMonth: 12,
        amount: 150000,
        waivedAmount: 0,
        writtenOffAmount: 0,
        paidAmount: 0,
        remainingAmount: 150000,
        isVoided: false,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ],
    adjustments: [],
  },
  {
    id: 'bill-2',
    billNumber: 'INV-202612-0002',
    payerUserId: 'user-stu-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Zaki',
    payerCodeSnapshot: '241001',
    admissionApplicationId: null,
    studentId: 'stu-1',
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodYear: null,
    periodMonth: null,
    issueDate: '2026-12-01T00:00:00.000Z',
    dueDate: null,
    isOpeningBalance: false,
    feePackageId: 'pkg-1',
    totalAmount: 500000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    paidAmount: 200000,
    remainingAmount: 300000,
    scheduleStatus: 'RUNNING' as const,
    status: 'PARTIAL' as const,
    maxInstallmentSemesters: 4,
    note: null,
    voidReason: null,
    issueJournalEntryId: 'je-b2',
    createdById: 'u-1',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    items: [
      {
        id: 'item-2',
        billId: 'bill-2',
        payerUserId: 'user-stu-1',
        feeTypeId: 'ft-gedung',
        fundId: 'fund-ppdb',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4102',
        description: 'Uang Gedung PPDB',
        periodYear: null,
        periodMonth: null,
        amount: 500000,
        waivedAmount: 0,
        writtenOffAmount: 0,
        paidAmount: 200000,
        remainingAmount: 300000,
        isVoided: false,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ],
    adjustments: [],
  },
]

const samplePayment = {
  id: 'pay-new',
  receiptNumber: 'KWT-202612-0002',
  paymentDate: '2026-12-04T00:00:00.000Z',
  payerUserId: 'user-stu-1',
  cashAccountId: 'ca-1',
  paymentMethod: 'CASH' as const,
  totalAmount: 250000,
  proofFileId: null,
  proofFile: null,
  note: null,
  status: 'POSTED' as const,
  voidReason: null,
  receivedById: 'u-admin',
  journalEntryId: 'je-1',
  createdAt: '2026-12-04T00:00:00.000Z',
  updatedAt: '2026-12-04T00:00:00.000Z',
  allocations: [],
}

const sampleReceipt = {
  school: {
    name: 'MTs Persis 241 Al-Ikhlash',
    address: 'Jl. Raya Garut No. 241',
    nsm: '121232050001',
    npsn: '20277777',
    phone: '0262-123456',
    email: 'info@mts241.sch.id',
  },
  paymentId: 'pay-new',
  receiptNumber: 'KWT-202612-0002',
  paymentDate: '2026-12-04T00:00:00.000Z',
  payerUserId: 'user-stu-1',
  payerKind: 'STUDENT' as const,
  payerName: 'Ahmad Zaki',
  payerCode: '241001',
  cashAccountId: 'ca-1',
  cashAccountName: 'Kas Tunai Bendahara',
  paymentMethod: 'CASH' as const,
  totalAmount: 250000,
  remainingAmount: 200000,
  scheduleStatus: 'RUNNING' as const,
  status: 'POSTED' as const,
  note: null,
  voidReason: null,
  receivedById: 'u-admin',
  journalEntryId: 'je-1',
  createdAt: '2026-12-04T00:00:00.000Z',
  items: [],
  bills: [],
}

function mountFormView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(PaymentFormView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('PaymentFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    routeQuery.current = {}
    held.codes = [
      'finance-payments.read',
      'finance-payments.create',
      'finance-bills.read',
      'finance-bills.create',
      'finance-fee-configs.read',
      'finance-reports.read',
    ]
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue([
      {
        id: 'ca-1',
        code: 'KAS_TUNAI',
        name: 'Kas Tunai Bendahara',
        type: 'CASH',
        coaAccountId: 'coa-1101',
        accountHolder: null,
        accountNumber: null,
        bankName: null,
        balance: 1000000,
        isDefault: true,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
    vi.mocked(referencesApi.searchStudents).mockResolvedValue(
      pageOf([
        {
          id: 'stu-1',
          userId: 'user-stu-1',
          nis: '241001',
          nisn: '001',
          status: 'ACTIVE',
          gradeId: 'grade-7',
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
          targetGradeId: 'grade-7',
        },
      ]),
    )
    vi.mocked(referencesApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
      { id: 'ay-2', name: '2027/2028', isActive: false },
    ])
    vi.mocked(referencesApi.listSemesters).mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        academicYearName: '2026/2027',
        typeId: null,
        typeName: 'Ganjil',
        isActive: true,
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        sequence: 1,
      },
    ])
    vi.mocked(feeConfigsApi.listFeeTypes).mockResolvedValue([
      {
        id: 'ft-spp',
        code: 'SPP_BULANAN',
        name: 'SPP Bulanan',
        fundId: 'fund-spp',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4101',
        billingCycle: 'MONTHLY',
        defaultAmount: 150000,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
      {
        id: 'ft-gedung',
        code: 'PPDB_GEDUNG',
        name: 'Bangunan / Gedung PPDB',
        fundId: 'fund-ppdb',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4102',
        billingCycle: 'ONE_TIME',
        defaultAmount: 900000,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
      {
        id: 'ft-ldks',
        code: 'LDKS',
        name: 'LDKS',
        fundId: 'fund-kegiatan',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1209',
        revenueCoaId: 'coa-4109',
        billingCycle: 'ONE_TIME',
        defaultAmount: 250000,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
    vi.mocked(feeConfigsApi.listFeePackages).mockResolvedValue([])
    vi.mocked(billsApi.issue).mockResolvedValue(samplePayableBills[0])
    vi.mocked(billsApi.list).mockResolvedValue({
      data: samplePayableBills,
      meta: { total: 2, page: 1, limit: 100 },
    })
    vi.mocked(paymentsApi.list).mockResolvedValue({
      data: [samplePayment],
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(paymentsApi.getReceipt).mockResolvedValue(sampleReceipt)
  })

  it('allocates across bills with live total, rejects cap overflow and zero total, uploads proof, invalidates caches, and opens receipt dialog', async () => {
    vi.mocked(paymentsApi.create).mockResolvedValue(samplePayment)
    vi.mocked(paymentsApi.uploadProof).mockResolvedValue({
      ...samplePayment,
      proofFileId: 'pf-1',
    })

    const { wrapper, invalidateSpy } = mountFormView()
    await flushPromises()

    const form = wrapper.get('[data-testid="payment-form-page"]')
    await form
      .get('[data-testid="payment-payer-kind-select"]')
      .setValue('APPLICANT')
    await flushPromises()
    expect(form.get('[data-testid="payment-payer-select"]').text()).toContain(
      'Bilal Hakim',
    )

    await form
      .get('[data-testid="payment-payer-kind-select"]')
      .setValue('STUDENT')
    await flushPromises()
    await form
      .get('[data-testid="payment-payer-select"]')
      .setValue('user-stu-1')
    await flushPromises()

    expect(billsApi.list).toHaveBeenCalledWith(
      expect.objectContaining({ payerUserId: 'user-stu-1' }),
    )
    expect(form.text()).toContain('SPP Desember 2026')
    expect(form.text()).toContain('Uang Gedung PPDB')
    expect(form.text()).toContain('Riwayat Pembayaran Terakhir')
    expect(form.text()).toContain('KWT-202612-0002')

    await form.trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(paymentsApi.create).not.toHaveBeenCalled()

    await form.get('[data-testid="alloc-input-item-1"]').setValue('200000')
    await flushPromises()
    expect(form.get('[data-testid="alloc-error-item-1"]').text()).toContain(
      'melebihi sisa',
    )

    await form.get('[data-testid="alloc-input-item-1"]').setValue('100000')
    await form.get('[data-testid="alloc-input-item-2"]').setValue('150000')
    await flushPromises()

    expect(
      form.get('[data-testid="payment-total-allocated"]').text(),
    ).toContain('250.000')

    const validFile = new File(['%PDF-1.4'], 'bukti.pdf', {
      type: 'application/pdf',
    })
    const fileInput = form.get('input[type="file"]')
    Object.defineProperty(fileInput.element, 'files', {
      value: [validFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    await form.trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(paymentsApi.create).toHaveBeenCalledWith(
      expect.objectContaining({
        payerUserId: 'user-stu-1',
        cashAccountId: 'ca-1',
        paymentMethod: 'CASH',
        allocations: [
          { billId: 'bill-1', billItemId: 'item-1', amount: 100000 },
          { billId: 'bill-2', billItemId: 'item-2', amount: 150000 },
        ],
      }),
    )
    expect(paymentsApi.uploadProof).toHaveBeenCalledWith('pay-new', validFile)
    expect(paymentsApi.getReceipt).toHaveBeenCalledWith('pay-new')
    for (const key of [
      ['finance', 'payments'],
      ['finance', 'bills'],
      ['finance', 'dashboard'],
      ['finance', 'accounts'],
      ['finance', 'journals'],
    ]) {
      expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: key })
    }
    wrapper.unmount()
  })

  it('finds a student after the first hundred rows', async () => {
    const students = Array.from({ length: 450 }, (_, index) => ({
      id: `stu-${index + 1}`,
      userId: `user-stu-${index + 1}`,
      nis: String(index + 1),
      nisn: String(index + 1),
      status: 'ACTIVE' as const,
      gradeId: 'grade-7',
      gradeName: 'Kelas VII',
      fullName: `Siswa ${index + 1}`,
    }))
    vi.mocked(referencesApi.searchStudents).mockImplementation((query) =>
      Promise.resolve(pageOf(students, query?.page ?? 1, query?.limit ?? 20)),
    )

    const { wrapper } = mountFormView()
    await flushPromises()
    await flushPromises()

    expect(
      wrapper.get('[data-testid="payment-payer-select"]').text(),
    ).toContain('Siswa 450')
    wrapper.unmount()
  })

  it('pre-fills payer from route query, rejects oversized proof files, and surfaces proof upload failure toast', async () => {
    routeQuery.current = { payerUserId: 'user-stu-1', payerKind: 'STUDENT' }
    vi.mocked(paymentsApi.create).mockResolvedValue({
      ...samplePayment,
      id: 'pay-partial',
      receiptNumber: 'KWT-202612-0003',
    })
    vi.mocked(paymentsApi.uploadProof).mockRejectedValue({
      response: { status: 400, data: { message: 'Upload gagal' } },
    })

    const { wrapper, invalidateSpy } = mountFormView()
    await flushPromises()

    expect(billsApi.list).toHaveBeenCalledWith(
      expect.objectContaining({ payerUserId: 'user-stu-1' }),
    )

    const form = wrapper.get('[data-testid="payment-form-page"]')
    const oversizedFile = new File(['x'], 'big.pdf', {
      type: 'application/pdf',
    })
    Object.defineProperty(oversizedFile, 'size', { value: 6 * 1024 * 1024 })
    const fileInput = form.get('input[type="file"]')
    Object.defineProperty(fileInput.element, 'files', {
      value: [oversizedFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()
    expect(form.text()).toContain('maksimal 5 MB')

    const validFile = new File(['img'], 'bukti.png', { type: 'image/png' })
    Object.defineProperty(fileInput.element, 'files', {
      value: [validFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    await form.get('[data-testid="alloc-input-item-1"]').setValue('100000')
    await form.trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(toast.error).toHaveBeenCalledWith(
      'Pembayaran KWT-202612-0003 tercatat, namun bukti gagal diunggah: Upload gagal',
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'payments'],
    })
    wrapper.unmount()
  })

  it('groups payable items by activity with filter chips, fills group remaining, and issues a quick bill via + Tagihan Cepat', async () => {
    routeQuery.current = { payerUserId: 'user-stu-1', payerKind: 'STUDENT' }
    const { wrapper, invalidateSpy } = mountFormView()
    await flushPromises()

    expect(wrapper.find('[data-testid="activity-chip-PPDB"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="activity-chip-SPP"]').exists()).toBe(
      true,
    )

    await wrapper.get('[data-testid="activity-chip-PPDB"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="activity-group-PPDB"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="activity-group-SPP"]').exists()).toBe(
      false,
    )

    await wrapper.get('[data-testid="fill-group-PPDB"]').trigger('click')
    await flushPromises()
    expect(
      wrapper.get('[data-testid="payment-total-allocated"]').text(),
    ).toContain('300.000')

    await wrapper
      .get('[data-testid="quick-issue-bill-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="quick-issue-bill-dialog"]')
    await dialog
      .get('[data-testid="quick-issue-fee-type-select"]')
      .setValue('ft-ldks')
    await flushPromises()
    await dialog
      .get('[data-testid="quick-issue-submit-button"]')
      .trigger('click')
    await flushPromises()

    expect(billsApi.issue).toHaveBeenCalledWith(
      expect.objectContaining({
        payerKind: 'STUDENT',
        payerUserId: 'user-stu-1',
        feeTypeId: 'ft-ldks',
        academicYearId: 'ay-1',
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'bills'],
    })
    wrapper.unmount()
  })
})
