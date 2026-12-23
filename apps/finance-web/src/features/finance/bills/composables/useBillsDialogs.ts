import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ref } from 'vue'
import { BILL_STATUS_LABELS, PAYER_KIND_LABELS } from '../../shared/config'
import type {
  BulkSppPayload,
  BulkSppResult,
  IssueBillPayload,
  StudentBillItem,
} from '../../shared/types'

export function exportBillsToCsv(
  bills: StudentBillItem[],
  gradeNameByUserId: ReadonlyMap<string, string>,
) {
  downloadCsv(
    'tagihan-santri.csv',
    [
      'No. Tagihan',
      'Nama Pembayar',
      'Kode',
      'Tingkat / Kelas',
      'Kategori',
      'Tgl Terbit',
      'Jatuh Tempo',
      'Total',
      'Dibayar',
      'Sisa Tagihan',
      'Status',
    ],
    bills.map((row) => [
      row.billNumber,
      row.payerNameSnapshot,
      row.payerCodeSnapshot,
      gradeNameByUserId.get(row.payerUserId) ?? '-',
      PAYER_KIND_LABELS[row.payerKind],
      formatDate(row.issueDate),
      formatDate(row.dueDate),
      row.totalAmount,
      row.paidAmount,
      row.remainingAmount,
      BILL_STATUS_LABELS[row.status],
    ]),
  )
}

export function useBillsDialogs(actions: {
  issueBill: (payload: IssueBillPayload) => Promise<StudentBillItem>
  runBulkSpp: (payload: BulkSppPayload) => Promise<BulkSppResult>
}) {
  const filterOpen = ref(false)
  const issueDialogOpen = ref(false)
  const issueError = ref<string | null>(null)
  const bulkDialogOpen = ref(false)
  const bulkError = ref<string | null>(null)
  const bulkResult = ref<BulkSppResult | null>(null)

  function openIssueDialog() {
    issueError.value = null
    issueDialogOpen.value = true
  }

  function openBulkDialog() {
    bulkError.value = null
    bulkResult.value = null
    bulkDialogOpen.value = true
  }

  async function handleIssue(payload: IssueBillPayload) {
    issueError.value = null
    try {
      await actions.issueBill(payload)
      issueDialogOpen.value = false
    } catch (error: unknown) {
      issueError.value = readServiceError(
        error,
        'Gagal menerbitkan tagihan.',
      )
    }
  }

  async function handleBulkSpp(payload: BulkSppPayload) {
    bulkError.value = null
    try {
      bulkResult.value = await actions.runBulkSpp(payload)
    } catch (error: unknown) {
      bulkError.value = readServiceError(
        error,
        'Gagal membuat tagihan SPP massal.',
      )
    }
  }

  return {
    filterOpen,
    issueDialogOpen,
    issueError,
    bulkDialogOpen,
    bulkError,
    bulkResult,
    openIssueDialog,
    openBulkDialog,
    handleIssue,
    handleBulkSpp,
  }
}
