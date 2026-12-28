// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { toast } from 'vue-sonner'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { transactionsApi } from '../api/transactionsApi'
import ApprovalsView from './ApprovalsView.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

vi.mock('../api/transactionsApi', () => ({
  transactionsApi: {
    list: vi.fn(),
    approve: vi.fn(),
    reject: vi.fn(),
    downloadProof: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
    listCategories: vi.fn(),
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
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-disabled="disabled"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const dateRangeStub = defineComponent({
  props: { modelValue: Object },
  emits: ['update:modelValue'],
  template: '<div data-testid="date-range-stub" />',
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
  DateRangePicker: dateRangeStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const pendingTx = {
  id: 'tx-pending-1',
  documentNumber: 'KK-202612-0005',
  direction: 'OUTFLOW' as const,
  transactionDate: '2026-12-04T00:00:00.000Z',
  cashAccountId: 'ca-1',
  fundId: 'fund-spp',
  categoryId: 'cat-out',
  amount: 325000,
  description: 'Pembayaran cetak soal UAS',
  counterparty: 'Percetakan Amanah',
  proofFileId: 'pf-5',
  proofFile: {
    id: 'pf-5',
    originalName: 'nota-cetak.pdf',
    mimeType: 'application/pdf',
    sizeBytes: 2048,
    storageKey: 'finance/proofs/tx-pending-1',
    uploadedById: 'u-2',
    createdAt: '2026-12-04T00:00:00.000Z',
  },
  status: 'PENDING_APPROVAL' as const,
  budgetWarningConfirmed: false,
  createdById: 'u-2',
  submittedAt: '2026-12-04T01:00:00.000Z',
  approvedById: null,
  approvedAt: null,
  rejectionReason: null,
  voidReason: null,
  journalEntryId: null,
  createdAt: '2026-12-04T00:00:00.000Z',
  updatedAt: '2026-12-04T00:00:00.000Z',
}

function mountApprovals() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(ApprovalsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('ApprovalsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    URL.createObjectURL = vi.fn(() => 'blob:proof-1')
    URL.revokeObjectURL = vi.fn()
    vi.mocked(transactionsApi.list).mockResolvedValue({
      data: [pendingTx],
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue([
      {
        id: 'ca-1',
        code: 'KAS_TUNAI',
        name: 'Kas Tunai Bendahara',
        type: 'CASH',
        bankName: null,
        accountNumber: null,
        accountHolder: null,
        coaAccountId: 'coa-1101',
        isDefault: true,
        isActive: true,
        balance: 2000000,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
    vi.mocked(fundsApi.listFunds).mockResolvedValue([
      {
        id: 'fund-spp',
        code: 'SPP',
        name: 'Dana SPP',
        restriction: 'UNRESTRICTED',
        kind: 'OPERATIONAL',
        description: null,
        isSystem: false,
        isActive: true,
        sortOrder: 1,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
        cashBalance: 1500000,
      },
    ])
    vi.mocked(fundsApi.listCategories).mockResolvedValue([
      {
        id: 'cat-out',
        fundId: 'fund-spp',
        code: 'ATK',
        name: 'Pembelian ATK',
        direction: 'OUTFLOW',
        scope: 'GENERAL',
        coaAccountId: 'coa-5101',
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
  })

  it('displays PENDING_APPROVAL queue, opens review dialog via Tinjau with proof download, and approves with cache invalidation', async () => {
    vi.mocked(transactionsApi.downloadProof).mockResolvedValue(
      new Blob(['%PDF-1.4'], { type: 'application/pdf' }),
    )
    vi.mocked(transactionsApi.approve).mockResolvedValue({
      ...pendingTx,
      status: 'APPROVED',
      journalEntryId: 'je-10',
    })

    const { wrapper, invalidateSpy } = mountApprovals()
    await flushPromises()

    expect(transactionsApi.list).toHaveBeenCalledWith(
      expect.objectContaining({ status: 'PENDING_APPROVAL' }),
    )
    expect(
      wrapper.find('[data-testid="approvals-mobile-filter"]').exists(),
    ).toBe(true)
    expect(wrapper.text()).toContain('KK-202612-0005')
    expect(
      wrapper.find('[data-testid="approval-detail-dialog"]').exists(),
    ).toBe(false)

    const cell = wrapper
      .findAllComponents(ActionCell)
      .find((item) => item.attributes('data-approval-id') === 'tx-pending-1')
    expect(cell).toBeDefined()
    cell!.vm.$emit('view')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="approval-detail-dialog"]')
    expect(dialog.text()).toContain('Pembayaran cetak soal UAS')
    expect(dialog.text()).toContain('nota-cetak.pdf')

    await dialog.get('[data-testid="download-approval-proof"]').trigger('click')
    await flushPromises()
    expect(transactionsApi.downloadProof).toHaveBeenCalledWith('tx-pending-1')

    await dialog
      .get('[data-testid="approve-transaction-button"]')
      .trigger('click')
    await flushPromises()
    expect(transactionsApi.approve).toHaveBeenCalledWith('tx-pending-1', {
      confirmOverBudget: false,
    })
    expect(
      wrapper.find('[data-testid="approval-detail-dialog"]').exists(),
    ).toBe(false)

    for (const key of [
      ['finance', 'transactions'],
      ['finance', 'dashboard'],
      ['finance', 'accounts'],
      ['finance', 'cash-accounts'],
      ['finance', 'funds'],
      ['finance', 'journals'],
    ]) {
      expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: key })
    }
    wrapper.unmount()
  })

  it('opens reject modal requiring non-empty rejectionReason via zod', async () => {
    vi.mocked(transactionsApi.reject).mockResolvedValue({
      ...pendingTx,
      status: 'REJECTED',
      rejectionReason: 'Kwitansi belum ditandatangani',
    })

    const { wrapper, invalidateSpy } = mountApprovals()
    await flushPromises()

    const cell = wrapper
      .findAllComponents(ActionCell)
      .find((item) => item.attributes('data-approval-id') === 'tx-pending-1')
    cell!.vm.$emit('view')
    await flushPromises()

    await wrapper
      .get('[data-testid="reject-transaction-button"]')
      .trigger('click')
    await flushPromises()

    const rejectDialog = wrapper.get(
      '[data-testid="reject-transaction-dialog"]',
    )
    await rejectDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transactionsApi.reject).not.toHaveBeenCalled()
    expect(rejectDialog.text()).toContain('wajib diisi')

    await rejectDialog
      .get('textarea[name="rejectionReason"]')
      .setValue('Kwitansi belum ditandatangani')
    await rejectDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transactionsApi.reject).toHaveBeenCalledWith('tx-pending-1', {
      rejectionReason: 'Kwitansi belum ditandatangani',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'transactions'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'dashboard'],
    })
    wrapper.unmount()
  })

  it('suppresses the toast on OVER_BUDGET_CONFIRMATION_REQUIRED, shows budget details, and resets overBudgetTarget when retry fails with another error', async () => {
    vi.mocked(transactionsApi.approve)
      .mockRejectedValueOnce({
        response: {
          data: {
            code: 'OVER_BUDGET_CONFIRMATION_REQUIRED',
            message: 'Over budget confirmation required',
            data: {
              planned: 500000,
              realized: 450000,
              projected: 775000,
              overage: 275000,
            },
          },
        },
      })
      .mockRejectedValueOnce({
        response: {
          data: {
            code: 'FUND_BALANCE_INSUFFICIENT',
            message: 'Fund balance insufficient',
          },
        },
      })

    const { wrapper } = mountApprovals()
    await flushPromises()

    const cell = wrapper
      .findAllComponents(ActionCell)
      .find((item) => item.attributes('data-approval-id') === 'tx-pending-1')
    const approveMenu = (
      cell!.props('items') as {
        label: string
        question: { title: string; description: string }
        onClick: () => void
      }[]
    ).find((item) => item.label === 'Setujui')
    expect(approveMenu!.question.title).toBe('Setujui KK-202612-0005?')
    expect(approveMenu!.question.description).toContain('325.000')
    approveMenu!.onClick()
    await flushPromises()

    expect(toast.error).not.toHaveBeenCalled()
    const overBudgetDialog = wrapper.get(
      '[data-testid="over-budget-confirm-dialog"]',
    )
    expect(overBudgetDialog.text()).toContain('Konfirmasi Melebihi Anggaran')
    expect(overBudgetDialog.text()).toContain('Dana SPP')
    expect(overBudgetDialog.text()).toContain('Pembelian ATK')
    expect(overBudgetDialog.text()).toContain('500.000')
    expect(overBudgetDialog.text()).toContain('450.000')
    expect(overBudgetDialog.text()).toContain('325.000')
    expect(overBudgetDialog.text()).toContain('275.000')

    const confirmBtn = overBudgetDialog.get(
      '[data-testid="confirm-over-budget-button"]',
    )
    expect(confirmBtn.text()).toContain('Lanjutkan Tetap Setujui')
    await confirmBtn.trigger('click')
    await flushPromises()

    expect(transactionsApi.approve).toHaveBeenLastCalledWith('tx-pending-1', {
      confirmOverBudget: true,
    })
    expect(toast.error).toHaveBeenCalledTimes(1)
    expect(
      wrapper.find('[data-testid="over-budget-confirm-dialog"]').exists(),
    ).toBe(false)
    wrapper.unmount()
  })
})
