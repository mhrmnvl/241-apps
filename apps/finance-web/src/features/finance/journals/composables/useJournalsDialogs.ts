import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import type {
  JournalEntryItem,
  PostManualJournalPayload,
} from '../../shared/types'
import { journalsService } from '../services/journalsService'
import { queryKeys } from '@/shared/queryKeys'

interface JournalsDialogDeps {
  journals: Readonly<Ref<JournalEntryItem[]>>
  postManual: (payload: PostManualJournalPayload) => Promise<JournalEntryItem>
  reverseJournal: (args: {
    id: string
    reason: string
    reversalDate?: string
  }) => Promise<JournalEntryItem>
}

export function useJournalsDialogs(deps: JournalsDialogDeps) {
  const filterOpen = ref(false)
  const manualOpen = ref(false)
  const manualError = ref<string | null>(null)
  const detailId = ref<string | null>(null)
  const detailOpen = ref(false)
  const reverseTarget = ref<JournalEntryItem | null>(null)
  const reverseError = ref<string | null>(null)

  const detailQuery = useQuery({
    queryKey: queryKeys.journalsDetail(detailId),
    queryFn: () => journalsService.getById(detailId.value!),
    enabled: computed(() => detailOpen.value && Boolean(detailId.value)),
  })

  const detailEntry = computed(
    () =>
      detailQuery.data.value ??
      deps.journals.value.find((entry) => entry.id === detailId.value) ??
      null,
  )

  function openManual() {
    manualError.value = null
    manualOpen.value = true
  }

  function openDetail(entry: JournalEntryItem) {
    detailId.value = entry.id
    detailOpen.value = true
  }

  function openReverse(entry: JournalEntryItem) {
    reverseError.value = null
    reverseTarget.value = entry
  }

  async function handleManualSubmit(payload: PostManualJournalPayload) {
    manualError.value = null
    try {
      await deps.postManual(payload)
      manualOpen.value = false
    } catch (error: unknown) {
      manualError.value = readServiceError(
        error,
        'Gagal memposting jurnal manual.',
      )
    }
  }

  async function handleReverse(payload: {
    reason: string
    reversalDate?: string
  }) {
    if (!reverseTarget.value) return
    reverseError.value = null
    try {
      await deps.reverseJournal({
        id: reverseTarget.value.id,
        reason: payload.reason,
        reversalDate: payload.reversalDate,
      })
      reverseTarget.value = null
      detailOpen.value = false
    } catch (error: unknown) {
      reverseError.value = readServiceError(error, 'Gagal membalik jurnal.')
    }
  }

  return {
    filterOpen,
    manualOpen,
    manualError,
    detailOpen,
    detailEntry,
    detailLoading: computed(
      () => detailQuery.isFetching.value && !detailEntry.value,
    ),
    reverseTarget,
    reverseError,
    openManual,
    openDetail,
    openReverse,
    handleManualSubmit,
    handleReverse,
  }
}
