import { computed, ref, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { downloadArchiveBlob } from '@/features/correspondence/outgoing/composables/downloadArchive'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import { useAuthenticatedAsset } from '@/shared/api/useAuthenticatedAsset'
import { myDispositionsService } from '../services/myDispositionsService'
import type {
  ListMyDispositionsQuery,
  MyDisposition,
  UpdateMyDispositionPayload,
} from '../types'

const STATUS_FILTER_VALUES = ['ALL', 'PENDING', 'IN_PROGRESS', 'DONE'] as const

export function hasMyDispositionAttachment(item: MyDisposition): boolean {
  return Boolean(
    item.incomingLetter.fileStorageKey || item.incomingLetter.fileOriginalName,
  )
}

export async function triggerMyDispositionFileDownload(
  id: string,
  fallbackName?: string | null,
): Promise<void> {
  const blob = await myDispositionsService.downloadIncomingFile(id)
  const filename = fallbackName?.trim() || `lampiran-disposisi-${id}`
  downloadArchiveBlob(blob, filename)
}

export async function downloadMyDispositionFileWithToast(
  item: MyDisposition,
): Promise<void> {
  try {
    await triggerMyDispositionFileDownload(
      item.id,
      item.incomingLetter.fileOriginalName,
    )
  } catch (error: unknown) {
    toast.error(
      extractCorrespondenceError(error, 'Gagal mengunduh berkas scan surat.'),
    )
  }
}

export function useMyDispositions() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const statusFilter = useQueryState(
    'status',
    queryEnum(STATUS_FILTER_VALUES, 'ALL'),
  )
  const search = useQueryState('search', queryString(''))
  const previewTarget = ref<MyDisposition | null>(null)

  const canUpdateOwn = computed(() =>
    hasPermission('correspondence-dispositions.update-own'),
  )

  const listQueryParams = computed<ListMyDispositionsQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    status: statusFilter.value === 'ALL' ? undefined : statusFilter.value,
    search: search.value.trim() || undefined,
  }))

  const dispositionsQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'my-dispositions',
      listQueryParams.value,
    ]),
    queryFn: () => myDispositionsService.list(listQueryParams.value),
  })

  const scanAsset = useAuthenticatedAsset(
    () => {
      const target = previewTarget.value
      if (!target || !hasMyDispositionAttachment(target)) {
        return Promise.resolve(null)
      }
      return myDispositionsService.downloadIncomingFile(target.id)
    },
    { immediate: false },
  )

  function openScanPreview(item: MyDisposition): void {
    previewTarget.value = item
    if (hasMyDispositionAttachment(item)) {
      void scanAsset.reload()
      return
    }
    scanAsset.clear()
  }

  function closeScanPreview(): void {
    previewTarget.value = null
    scanAsset.clear()
  }

  function withPageReset<T>(target: Ref<T>): (next: T) => void {
    return (next) => {
      target.value = next
      page.value = 1
    }
  }

  function setPage(nextPage: number): void {
    page.value = nextPage
  }

  function resetFilters(): void {
    statusFilter.value = 'ALL'
    search.value = ''
    page.value = 1
  }

  const updateStatusMutation = useMutation({
    mutationFn: (input: { id: string; payload: UpdateMyDispositionPayload }) =>
      myDispositionsService.update(input.id, input.payload),
    onSuccess: (updated) => {
      if (previewTarget.value?.id === updated.id) {
        previewTarget.value = updated
      }
      void queryClient.invalidateQueries({
        queryKey: ['correspondence', 'my-dispositions'],
      })
      void queryClient.invalidateQueries({
        queryKey: ['correspondence', 'dashboard'],
      })
      toast.success('Status disposisi berhasil diperbarui.')
    },
  })

  return {
    canUpdateOwn,
    page,
    pageSize,
    statusFilter,
    search,
    setPage,
    setPageSize: withPageReset(pageSize),
    setStatusFilter: withPageReset(statusFilter),
    setSearch: withPageReset(search),
    resetFilters,
    dispositions: computed(() => dispositionsQuery.data.value?.data ?? []),
    meta: computed(
      () =>
        dispositionsQuery.data.value?.meta ?? {
          total: 0,
          page: 1,
          limit: pageSize.value,
        },
    ),
    isLoading: dispositionsQuery.isPending,
    isError: dispositionsQuery.isError,
    refetch: dispositionsQuery.refetch,
    scanUrl: scanAsset.objectUrl,
    scanLoading: scanAsset.loading,
    scanError: scanAsset.error,
    reloadScan: scanAsset.reload,
    openScanPreview,
    closeScanPreview,
    downloadIncomingFile: downloadMyDispositionFileWithToast,
    updateStatusMutation,
  }
}
