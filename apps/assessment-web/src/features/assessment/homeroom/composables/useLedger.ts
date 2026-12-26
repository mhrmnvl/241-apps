import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import {
  buildLedgerHtml,
  closePrintTab,
  openPrintTab,
  writeAndPrintHtml,
} from '@/shared/print'
import { loadFailure } from '@/shared/api/loadFailure'
import { homeroomApi } from '../api/homeroomApi'
import { homeroomKeys } from '../queryKeys'
import type { LedgerRow } from '../types'
import { useHomeroomClassroom } from './useHomeroomClassroom'
import { useHomeroomSharedScope } from './useHomeroomSharedScope'

export function useLedger(options?: { mineOnly?: boolean; shared?: boolean }) {
  const mineOnly = options?.mineOnly ?? false
  const scope = options?.shared
    ? useHomeroomSharedScope()
    : {
        ...useHomeroomClassroom(
          (semesterId) =>
            homeroomApi.getClassrooms(
              semesterId,
              mineOnly ? { mineOnly: true } : undefined,
            ),
          mineOnly ? 'homeroom-ledger-mine' : 'homeroom-ledger',
        ),
        showFilters: computed(() => false),
      }
  const printing = ref(false)

  watch(
    () => scope.classroomOptions.value,
    (list) => {
      if (
        mineOnly &&
        (!scope.selectedClassroomId.value ||
          scope.selectedClassroomId.value === EVERY_CLASSROOM) &&
        list[0]
      ) {
        scope.selectedClassroomId.value = list[0].id
      }
    },
    { immediate: true },
  )

  const classroomId = computed(() =>
    scope.selectedClassroomId.value === EVERY_CLASSROOM
      ? null
      : scope.selectedClassroomId.value,
  )

  const ledgerQuery = useQuery({
    queryKey: computed(() =>
      homeroomKeys.ledger(
        classroomId.value ?? '',
        scope.selectedSemesterId.value,
      ),
    ),
    queryFn: () =>
      homeroomApi.getLedger(
        classroomId.value ?? '',
        scope.selectedSemesterId.value || undefined,
      ),
    enabled: computed(() => classroomId.value !== null),
  })

  const ledger = computed(() =>
    classroomId.value ? (ledgerQuery.data.value ?? null) : null,
  )
  const subjects = computed(() => ledger.value?.subjects ?? [])
  const rows = computed<LedgerRow[]>(() =>
    (ledger.value?.students ?? []).map((student, index) => ({
      ...student,
      no: index + 1,
    })),
  )

  const loading = computed(
    () => classroomId.value !== null && ledgerQuery.isPending.value,
  )

  const emptyMessage = computed(() => {
    if (scope.classroomOptions.value.length === 0) {
      return 'Tidak ada kelas yang bisa Anda lihat di semester ini.'
    }
    if (!classroomId.value) return 'Pilih tingkat dan kelas terlebih dahulu.'
    return 'Belum ada nilai untuk kelas ini.'
  })

  async function print() {
    const data = ledger.value
    if (!data) return
    const tab = openPrintTab()
    if (!tab) {
      toast.error('Pop-up diblokir browser. Izinkan pop-up untuk mencetak.')
      return
    }
    printing.value = true
    try {
      await writeAndPrintHtml(tab, buildLedgerHtml(data))
    } catch {
      closePrintTab(tab)
      toast.error('Gagal mencetak legger.')
    } finally {
      printing.value = false
    }
  }

  return {
    ...scope,
    failure: loadFailure(scope.failure, ledgerQuery),
    classroomId,
    ledger,
    subjects,
    rows,
    loading,
    printing,
    emptyMessage,
    print,
  }
}
