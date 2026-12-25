// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { billsApi } from '../api/billsApi'
import BillDetailView from './BillDetailView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const pushMock = vi.hoisted(() => vi.fn())
const routeParams = vi.hoisted(() => ({ id: 'bill-1' }))

vi.mock('vue-router', () => ({
  useRoute: () => ({ params: routeParams }),
  useRouter: () => ({ push: pushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/billsApi', () => ({
  billsApi: {
    getById: vi.fn(),
    adjust: vi.fn(),
    void: vi.fn(),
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
  DatePicker: dateInputStub,
  FormattedNumberInput: numberInputStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleBill = {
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
  totalAmount: 300000,
  waivedAmount: 50000,
  writtenOffAmount: 0,
  paidAmount: 0,
  remainingAmount: 250000,
  scheduleStatus: 'RUNNING' as const,
  status: 'OPEN' as const,
  maxInstallmentSemesters: null,
  note: 'Tagihan semester ganjil',
  voidReason: null,
  issueJournalEntryId: 'je-1',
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
      description: 'SPP Bulanan MTs (12/2026)',
      periodYear: 2026,
      periodMonth: 12,
      amount: 300000,
      waivedAmount: 50000,
      writtenOffAmount: 0,
      paidAmount: 0,
      remainingAmount: 250000,
      isVoided: false,
      createdAt: '2026-12-01T00:00:00.000Z',
      updatedAt: '2026-12-01T00:00:00.000Z',
    },
  ],
  adjustments: [
    {
      id: 'adj-1',
      billId: 'bill-1',
      billItemId: 'item-1',
      kind: 'WAIVER' as const,
      amount: 50000,
      reason: 'Keringanan awal',
      approvedById: 'u-2',
      journalEntryId: 'je-adj-1',
      createdAt: '2026-12-02T00:00:00.000Z',
    },
  ],
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(BillDetailView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('BillDetailView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    routeParams.id = 'bill-1'
    held.codes = [
      'finance-bills.read',
      'finance-bills.adjust',
      'finance-bills.void',
    ]
    vi.mocked(billsApi.getById).mockResolvedValue(sampleBill)
  })

  it('renders bill summary, itemized breakdown, adjustment history, and submits WAIVER/WRITEOFF within itemRemaining', async () => {
    vi.mocked(billsApi.adjust).mockResolvedValue({
      ...sampleBill,
      writtenOffAmount: 100000,
      remainingAmount: 150000,
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('INV-202612-0001')
    expect(wrapper.text()).toContain('Ahmad Zaki')
    expect(wrapper.text()).toContain('SPP Bulanan MTs (12/2026)')
    expect(wrapper.text()).toContain('Keringanan awal')

    await wrapper
      .get('[data-testid="open-adjust-bill-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="adjust-bill-dialog"]')
    await dialog.get('[data-testid="adjust-kind-select"]').setValue('WRITEOFF')
    await dialog.get('[data-testid="adjust-amount-input"]').setValue('300000')
    await dialog.get('textarea[name="reason"]').setValue('Piutang macet')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(billsApi.adjust).not.toHaveBeenCalled()

    await dialog.get('[data-testid="adjust-amount-input"]').setValue('100000')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(billsApi.adjust).toHaveBeenCalledWith(
      'bill-1',
      expect.objectContaining({
        kind: 'WRITEOFF',
        itemId: 'item-1',
        amount: 100000,
        reason: 'Piutang macet',
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'bills'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'journals'],
    })
    wrapper.unmount()
  })

  it('voids unpaid bill with mandatory voidReason and disables/hides void button when paidAmount > 0', async () => {
    vi.mocked(billsApi.void).mockResolvedValue({
      ...sampleBill,
      status: 'VOIDED',
      remainingAmount: 0,
      voidReason: 'Salah tarif',
    })

    const { wrapper } = mountView()
    await flushPromises()

    await wrapper.get('[data-testid="open-void-bill-button"]').trigger('click')
    await flushPromises()

    const voidDialog = wrapper.get('[data-testid="void-reason-dialog"]')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(billsApi.void).not.toHaveBeenCalled()

    await voidDialog.get('textarea[name="voidReason"]').setValue('Salah tarif')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(billsApi.void).toHaveBeenCalledWith('bill-1', {
      voidReason: 'Salah tarif',
    })
    wrapper.unmount()

    vi.mocked(billsApi.getById).mockResolvedValue({
      ...sampleBill,
      paidAmount: 50000,
      remainingAmount: 200000,
      scheduleStatus: 'RUNNING',
      status: 'PARTIAL',
    })
    const paidView = mountView()
    await flushPromises()

    const voidBtn = paidView.wrapper.find(
      '[data-testid="open-void-bill-button"]',
    )
    if (voidBtn.exists()) {
      expect((voidBtn.element as HTMLButtonElement).disabled).toBe(true)
    }
    expect(
      paidView.wrapper.get('[data-testid="void-bill-blocked-hint"]').text(),
    ).toContain('pembayaran')
    paidView.wrapper.unmount()
  })
})
