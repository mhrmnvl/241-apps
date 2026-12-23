import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type { AdjustBillPayload, VoidBillPayload } from '../../shared/types'
import { billsService } from '../services/billsService'

export function useBillDetail(billId: Ref<string>) {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const canRead = computed(() => hasPermission('finance-bills.read'))
  const canAdjust = computed(() => hasPermission('finance-bills.adjust'))
  const canVoid = computed(() => hasPermission('finance-bills.void'))

  const billQuery = useQuery({
    queryKey: ['finance', 'bills', 'detail', billId],
    queryFn: () => billsService.getById(billId.value),
    enabled: computed(() => canRead.value && Boolean(billId.value)),
  })

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [['finance', 'bills']])
  }

  const adjustMutation = useMutation({
    mutationFn: ({ id, payload }: { id: string; payload: AdjustBillPayload }) =>
      billsService.adjust(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Koreksi tagihan ${updated.billNumber} berhasil disimpan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal menyimpan koreksi tagihan.'),
      )
    },
  })

  const voidMutation = useMutation({
    mutationFn: ({ id, payload }: { id: string; payload: VoidBillPayload }) =>
      billsService.void(id, payload),
    onSuccess: async (voided) => {
      toast.success(`Tagihan ${voided.billNumber} telah dibatalkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal membatalkan tagihan.'))
    },
  })

  return {
    canRead,
    canAdjust,
    canVoid,
    bill: computed(() => billQuery.data.value ?? null),
    isPending: billQuery.isPending,
    isError: billQuery.isError,
    refetch: billQuery.refetch,
    adjustMutation,
    voidMutation,
  }
}
