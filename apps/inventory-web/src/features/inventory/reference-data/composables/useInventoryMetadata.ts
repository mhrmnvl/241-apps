import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { referenceDataService } from '../services/referenceDataService'
import { EMPTY_INVENTORY_METADATA } from '../types'

export const METADATA_QUERY_KEY = ['inventory', 'metadata'] as const

const METADATA_STALE_MS = 5 * 60 * 1000

export function useInventoryMetadata(options?: {
  requireRead?: MaybeRefOrGetter<boolean>
}) {
  const { can } = useRoleGuard()
  const enabled = computed(
    () =>
      toValue(options?.requireRead) === true ||
      can('inventory-reference-data.read'),
  )

  const query = useQuery({
    queryKey: METADATA_QUERY_KEY,
    queryFn: () => referenceDataService.getMetadata(),
    enabled,
    staleTime: METADATA_STALE_MS,
  })

  const metadata = computed(() => query.data.value ?? EMPTY_INVENTORY_METADATA)

  const errorMessage = computed(() =>
    query.isError.value
      ? readServiceError(
          query.error.value,
          'Gagal memuat data referensi inventaris. Pastikan akun Anda memiliki izin membaca data referensi.',
        )
      : null,
  )

  return {
    metadata,
    isPending: query.isPending,
    isError: query.isError,
    isFetching: query.isFetching,
    errorMessage,
    refetch: query.refetch,
  }
}
