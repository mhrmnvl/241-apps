import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { BORROWER_TYPE_LABELS } from '@/shared/labels'
import { policyService } from '../services/policyService'
import type { BorrowerType, UpdatePolicyInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function usePolicies() {
  const queryClient = useQueryClient()

  const query = useQuery({
    queryKey: queryKeys.policies,
    queryFn: () => policyService.list(),
  })

  const updateMutation = useMutation({
    mutationFn: ({
      borrowerType,
      payload,
    }: {
      borrowerType: BorrowerType
      payload: UpdatePolicyInput
    }) => policyService.update(borrowerType, payload),
    onSuccess: async (updated) => {
      toast.success(
        `Kebijakan ${BORROWER_TYPE_LABELS[updated.borrowerType]} berhasil diperbarui.`,
      )
      await queryClient.invalidateQueries({ queryKey: queryKeys.policies })
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperbarui kebijakan.'))
    },
  })

  return {
    policies: computed(() => query.data.value ?? []),
    isPending: query.isPending,
    isError: query.isError,
    refetch: query.refetch,
    updateMutation,
  }
}
