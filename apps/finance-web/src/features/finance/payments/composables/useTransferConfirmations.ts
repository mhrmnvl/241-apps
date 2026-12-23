import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { computed, ref, watch, type Ref } from 'vue'
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import { computeTotalPages } from '../../shared/pagination'
import type {
  ApproveTransferConfirmationPayload,
  ListTransferConfirmationsQuery,
  TransferConfirmationItem,
  TransferConfirmationStatus,
} from '../../shared/types'
import { transferConfirmationsService } from '../services/transferConfirmationsService'

export function useTransferConfirmations(canRead: Ref<boolean>) {
  const queryClient = useQueryClient()

  const page = ref(1)
  const statusFilter = ref<'ALL' | TransferConfirmationStatus>('PENDING')
  const search = ref('')

  watch([statusFilter, search], () => {
    page.value = 1
  })

  const queryParams = computed<ListTransferConfirmationsQuery>(() => ({
    page: page.value,
    limit: 20,
    ...(statusFilter.value !== 'ALL' && { status: statusFilter.value }),
    ...(search.value.trim() && { search: search.value.trim() }),
  }))

  const listQuery = useQuery({
    queryKey: ['finance', 'transfer-confirmations', queryParams],
    queryFn: () => transferConfirmationsService.list(queryParams.value),
    enabled: canRead,
    placeholderData: keepPreviousData,
  })

  const items = computed(() => listQuery.data.value?.data ?? [])
  const meta = computed(() => listQuery.data.value?.meta ?? null)
  const totalPages = computed(() =>
    meta.value ? computeTotalPages(meta.value.total, meta.value.limit) : 1,
  )

  const approveTarget = ref<TransferConfirmationItem | null>(null)
  const approveError = ref<string | null>(null)
  const rejectTarget = ref<TransferConfirmationItem | null>(null)
  const rejectionReason = ref('')
  const rejectError = ref<string | null>(null)

  const approveMutation = useMutation({
    mutationFn: (payload: {
      id: string
      body: ApproveTransferConfirmationPayload
    }) => transferConfirmationsService.approve(payload.id, payload.body),
    onSuccess: (approved) => {
      toast.success(
        `Transfer ${approved.confirmationNumber} diterima (${approved.studentPaymentReceiptNumber ?? 'Kuitansi diterbitkan'}).`,
      )
      void invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'transfer-confirmations'],
        ['finance', 'payments'],
        ['finance', 'bills'],
        ['finance', 'reports'],
      ])
    },
  })

  const rejectMutation = useMutation({
    mutationFn: (payload: { id: string; rejectionReason: string }) =>
      transferConfirmationsService.reject(payload.id, {
        rejectionReason: payload.rejectionReason,
      }),
    onSuccess: (rejected) => {
      toast.success(
        `Konfirmasi transfer ${rejected.confirmationNumber} ditolak.`,
      )
      void queryClient.invalidateQueries({
        queryKey: ['finance', 'transfer-confirmations'],
      })
    },
  })

  function openApprove(item: TransferConfirmationItem) {
    approveError.value = null
    approveTarget.value = item
  }

  function openReject(item: TransferConfirmationItem) {
    rejectError.value = null
    rejectionReason.value = ''
    rejectTarget.value = item
  }

  async function handleApprove(payload: {
    id: string
    body: ApproveTransferConfirmationPayload
  }) {
    approveError.value = null
    try {
      await approveMutation.mutateAsync(payload)
      approveTarget.value = null
    } catch (error: unknown) {
      approveError.value = readServiceError(
        error,
        'Gagal menyetujui konfirmasi transfer.',
      )
    }
  }

  async function handleReject() {
    if (!rejectTarget.value) return
    const trimmed = rejectionReason.value.trim()
    if (!trimmed) {
      rejectError.value = 'Alasan penolakan wajib diisi.'
      return
    }
    rejectError.value = null
    try {
      await rejectMutation.mutateAsync({
        id: rejectTarget.value.id,
        rejectionReason: trimmed,
      })
      rejectTarget.value = null
    } catch (error: unknown) {
      rejectError.value = readServiceError(
        error,
        'Gagal menolak konfirmasi transfer.',
      )
    }
  }

  async function handleDownloadProof(item: TransferConfirmationItem) {
    try {
      const blob = await transferConfirmationsService.downloadProof(item.id)
      downloadBlob(blob, item.proofFile.originalName)
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal mengunduh berkas bukti transfer.'),
      )
    }
  }

  return {
    page,
    statusFilter,
    search,
    listQuery,
    items,
    meta,
    totalPages,
    approveTarget,
    approveError,
    approveMutation,
    rejectTarget,
    rejectionReason,
    rejectError,
    rejectMutation,
    openApprove,
    openReject,
    handleApprove,
    handleReject,
    handleDownloadProof,
  }
}
