import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import {
  finalScoreApi,
  finalScoreKeys,
} from '@/features/assessment/final-score'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { arrangeNilaiSubjects } from '@/shared/print/arrangeRaporSubjects'
import { loadFailure } from '@/shared/api/loadFailure'
import { homeroomApi } from '../api/homeroomApi'
import type { ScoreStatusRow } from '../components/homeroomScoreStatusColumns'
import { homeroomKeys } from '../queryKeys'
import { useHomeroomSharedScope } from './useHomeroomSharedScope'

export function useHomeroomScoreStatus() {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()
  const scope = useHomeroomSharedScope()
  const search = ref('')
  const collapsed = ref(new Set<string>())
  const lockDialogOpen = ref(false)

  const classroomId = computed(() =>
    scope.selectedClassroomId.value &&
    scope.selectedClassroomId.value !== EVERY_CLASSROOM
      ? scope.selectedClassroomId.value
      : '',
  )

  const scoresQuery = useQuery({
    queryKey: computed(() =>
      finalScoreKeys.classroom(
        classroomId.value,
        scope.selectedSemesterId.value,
      ),
    ),
    queryFn: () =>
      finalScoreApi.getClassroom(
        classroomId.value,
        scope.selectedSemesterId.value || undefined,
      ),
    enabled: computed(
      () => Boolean(classroomId.value) && can('student-scores.read'),
    ),
  })

  const locked = computed(() => scoresQuery.data.value?.isLocked ?? false)
  const canManageLock = computed(() =>
    can('homeroom-records.manage', 'homeroom-records.manage-all'),
  )

  const toggleLockMutation = useMutation({
    mutationFn: async () => {
      const id = classroomId.value
      if (!id) return false
      const semesterId = scope.selectedSemesterId.value || undefined
      if (locked.value) {
        await homeroomApi.unlockClassroom(id, semesterId)
        return false
      }
      await homeroomApi.lockClassroom(id, semesterId)
      return true
    },
    onSuccess: async (nextLocked) => {
      lockDialogOpen.value = false
      toast.success(
        nextLocked
          ? 'Status nilai kelas dikunci.'
          : 'Kunci status nilai kelas dibuka.',
      )
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: finalScoreKeys.all }),
        queryClient.invalidateQueries({ queryKey: homeroomKeys.all }),
      ])
    },
    onError: (err) => {
      lockDialogOpen.value = false
      notifyAssessmentError(
        err,
        locked.value
          ? 'Gagal membuka kunci nilai kelas.'
          : 'Gagal mengunci nilai kelas.',
      )
    },
  })

  const isExpanded = (row: ScoreStatusRow) =>
    row.isGroup && !collapsed.value.has(row.key)

  function toggleGroup(row: ScoreStatusRow) {
    if (!row.isGroup) return
    const next = new Set(collapsed.value)
    if (next.has(row.key)) next.delete(row.key)
    else next.add(row.key)
    collapsed.value = next
  }

  const groupedRows = computed<ScoreStatusRow[]>(() => {
    const rawSubjects = scoresQuery.data.value?.subjects ?? []
    const arranged = arrangeNilaiSubjects(rawSubjects)
    const rows: ScoreStatusRow[] = []
    const groups = new Map<string, ScoreStatusRow>()

    for (const entry of arranged) {
      const sub = entry.subject
      const status: ScoreStatusRow['status'] = sub.hasUnsentChanges
        ? 'UNSENT_CHANGES'
        : sub.submission
          ? 'SENT'
          : 'NOT_SENT'
      const leaf: ScoreStatusRow = {
        key: sub.subjectId,
        no: '',
        name: sub.name,
        teacher: sub.teacherName ?? sub.submission?.submittedByName ?? '-',
        status,
        isGroup: false,
        isChild: false,
        children: [],
      }
      if (!entry.parentLabel) {
        leaf.no = String(rows.length + 1)
        rows.push(leaf)
        continue
      }
      let parent = groups.get(entry.parentLabel)
      if (!parent) {
        parent = {
          key: `group:${entry.parentLabel}`,
          no: String(rows.length + 1),
          name: entry.parentLabel,
          teacher: '',
          status: null,
          isGroup: true,
          isChild: false,
          children: [],
        }
        groups.set(entry.parentLabel, parent)
        rows.push(parent)
      }
      leaf.isChild = true
      leaf.no = `${String.fromCharCode(97 + parent.children.length)}.`
      parent.children.push(leaf)
    }
    return rows
  })

  const visibleRows = computed<ScoreStatusRow[]>(() => {
    const keyword = search.value.trim().toLowerCase()
    const result: ScoreStatusRow[] = []
    for (const row of groupedRows.value) {
      if (!row.isGroup) {
        if (
          !keyword ||
          `${row.name} ${row.teacher}`.toLowerCase().includes(keyword)
        ) {
          result.push(row)
        }
        continue
      }
      const matchingChildren = keyword
        ? row.children.filter((c) =>
            `${row.name} ${c.name} ${c.teacher}`
              .toLowerCase()
              .includes(keyword),
          )
        : row.children
      if (keyword && matchingChildren.length === 0) continue
      result.push(row)
      if (keyword || isExpanded(row)) {
        result.push(...matchingChildren)
      }
    }
    return result
  })

  return {
    failure: loadFailure(scope.failure, scoresQuery),
    showFilters: scope.showFilters,
    classroomId,
    search,
    locked,
    canManageLock,
    lockDialogOpen,
    locking: toggleLockMutation.isPending,
    loading: computed(
      () => Boolean(classroomId.value) && scoresQuery.isPending.value,
    ),
    visibleRows,
    isExpanded,
    toggleGroup,
    confirmToggleLock: () => toggleLockMutation.mutate(),
  }
}
