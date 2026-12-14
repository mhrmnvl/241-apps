import { computed, ref, watch } from 'vue'
import type { Ref } from 'vue'
import {
  filterPromotionRows,
  reconcilePromotionDecisions,
} from '../logic/promotionDecisions'
import type {
  PromotionRecommendationItem,
  PromotionStudentDecision,
} from '../types'

export function usePromotionTable(
  recommendations: Ref<PromotionRecommendationItem[]>,
  onUpdateDecisions: (decisions: PromotionStudentDecision[]) => void,
  targetAcademicYearId?: Ref<string>,
) {
  const decisions = ref<Map<string, PromotionStudentDecision>>(new Map())
  const searchQuery = ref('')
  const filterClass = ref('')
  const filterStatus = ref('all')
  const selectedIds = ref<Set<string>>(new Set())
  const showDeclineDialog = ref(false)
  const declineTarget = ref<string | null>(null)
  const declineReason = ref('')

  function emitDecisions() {
    onUpdateDecisions(Array.from(decisions.value.values()))
  }

  let lastTargetYearId = targetAcademicYearId?.value
  let lastItems: PromotionRecommendationItem[] | undefined

  watch(
    [recommendations, () => targetAcademicYearId?.value],
    ([items, currentTargetYearId]) => {
      const targetChanged = currentTargetYearId !== lastTargetYearId
      const sameArray = items === lastItems
      lastTargetYearId = currentTargetYearId
      lastItems = items
      if (targetChanged && sameArray) {
        decisions.value = new Map()
        selectedIds.value = new Set()
        emitDecisions()
        return
      }
      decisions.value = reconcilePromotionDecisions(
        items,
        targetChanged ? new Map() : decisions.value,
      )
      const classStillListed = items.some(
        (item) => item.sourceClassroomName === filterClass.value,
      )
      if (!classStillListed) filterClass.value = ''
      if (targetChanged || !classStillListed) selectedIds.value = new Set()
      emitDecisions()
    },
    { immediate: true },
  )

  watch(filterClass, () => {
    selectedIds.value = new Set()
  })

  const uniqueClasses = computed(() => {
    const set = new Set<string>()
    for (const row of recommendations.value) {
      if (row.sourceClassroomName) set.add(row.sourceClassroomName)
    }
    return Array.from(set).sort()
  })

  const filteredRows = computed(() =>
    filterPromotionRows(
      recommendations.value,
      decisions.value,
      filterClass.value,
      filterStatus.value,
      searchQuery.value,
    ),
  )

  const selectedVisibleRows = computed(() =>
    filteredRows.value.filter((row) => selectedIds.value.has(row.studentId)),
  )

  const allVisibleSelected = computed(
    () =>
      filteredRows.value.length > 0 &&
      filteredRows.value.every((row) => selectedIds.value.has(row.studentId)),
  )

  function toggleSelectAll() {
    const next = new Set(selectedIds.value)
    for (const row of filteredRows.value) {
      if (allVisibleSelected.value) next.delete(row.studentId)
      else next.add(row.studentId)
    }
    selectedIds.value = next
  }

  function toggleSelect(studentId: string) {
    const next = new Set(selectedIds.value)
    if (next.has(studentId)) next.delete(studentId)
    else next.add(studentId)
    selectedIds.value = next
  }

  function getDecision(studentId: string) {
    return decisions.value.get(studentId)
  }

  function approveStudent(studentId: string) {
    const decision = decisions.value.get(studentId)
    const rec = recommendations.value.find((row) => row.studentId === studentId)
    if (!decision || !rec) return
    decisions.value.set(studentId, {
      ...decision,
      approved: true,
      action: rec.recommendedAction,
      targetClassroomId: rec.targetClassroomId ?? undefined,
      declineReason: undefined,
    })
    emitDecisions()
  }

  function openDeclineDialog(studentId: string) {
    declineTarget.value = studentId
    declineReason.value = ''
    showDeclineDialog.value = true
  }

  function applyDecline(studentId: string, reason: string) {
    const decision = decisions.value.get(studentId)
    if (!decision) return
    decisions.value.set(studentId, {
      ...decision,
      approved: false,
      action: 'REPEAT',
      targetClassroomId: undefined,
      declineReason: reason,
    })
  }

  function confirmDecline() {
    const reason = declineReason.value.trim()
    if (!declineTarget.value || !reason) return
    applyDecline(declineTarget.value, reason)
    showDeclineDialog.value = false
    declineTarget.value = null
    declineReason.value = ''
    emitDecisions()
  }

  function setTargetClassroom(studentId: string, classroomId: string) {
    const decision = decisions.value.get(studentId)
    if (!decision) return
    decisions.value.set(studentId, {
      ...decision,
      targetClassroomId: classroomId,
    })
    emitDecisions()
  }

  function setTargetClassroomForSelected(classroomId: string) {
    for (const row of selectedVisibleRows.value) {
      const decision = decisions.value.get(row.studentId)
      if (!decision) continue
      decisions.value.set(row.studentId, {
        ...decision,
        targetClassroomId: classroomId,
      })
    }
    emitDecisions()
  }

  function bulkApprove() {
    for (const row of selectedVisibleRows.value) approveStudent(row.studentId)
    selectedIds.value = new Set()
  }

  function bulkDecline() {
    if (selectedIds.value.size === 0) return
    declineTarget.value = null
    declineReason.value = ''
    showDeclineDialog.value = true
  }

  function confirmBulkDecline() {
    const reason = declineReason.value.trim()
    if (!reason) return
    for (const row of selectedVisibleRows.value) {
      applyDecline(row.studentId, reason)
    }
    showDeclineDialog.value = false
    emitDecisions()
  }

  function handleConfirmDeclineModal() {
    if (declineTarget.value) confirmDecline()
    else confirmBulkDecline()
  }

  return {
    searchQuery,
    filterClass,
    filterStatus,
    selectedIds,
    selectedVisibleRows,
    showDeclineDialog,
    declineReason,
    uniqueClasses,
    filteredRows,
    allVisibleSelected,
    toggleSelectAll,
    toggleSelect,
    getDecision,
    approveStudent,
    setTargetClassroom,
    setTargetClassroomForSelected,
    openDeclineDialog,
    confirmDecline,
    bulkApprove,
    bulkDecline,
    confirmBulkDecline,
    handleConfirmDeclineModal,
  }
}
