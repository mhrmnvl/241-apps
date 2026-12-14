import type {
  PromotionClassroom,
  PromotionPayload,
  PromotionPreviewRow,
  PromotionRecommendationItem,
  PromotionStudentDecision,
  PromotionStudentPayload,
} from '../types'

export function reconcilePromotionDecisions(
  items: readonly PromotionRecommendationItem[],
  previous: ReadonlyMap<string, PromotionStudentDecision>,
): Map<string, PromotionStudentDecision> {
  const nextMap = new Map<string, PromotionStudentDecision>()
  for (const item of items) {
    const kept = previous.get(item.studentId)
    const sameCohort = kept?.sourceClassroomId === item.sourceClassroomId
    if (sameCohort && kept) {
      nextMap.set(
        item.studentId,
        kept.approved && !kept.targetClassroomId && item.targetClassroomId
          ? { ...kept, targetClassroomId: item.targetClassroomId }
          : kept,
      )
      continue
    }
    nextMap.set(item.studentId, {
      studentId: item.studentId,
      sourceClassroomId: item.sourceClassroomId,
      targetClassroomId: item.targetClassroomId ?? undefined,
      action: item.recommendedAction,
      approved: true,
      declineReason: undefined,
    })
  }
  return nextMap
}

export function filterPromotionRows(
  recommendations: readonly PromotionRecommendationItem[],
  decisions: ReadonlyMap<string, PromotionStudentDecision>,
  filterClass: string,
  filterStatus: string,
  searchQuery: string,
): PromotionRecommendationItem[] {
  if (!filterClass) return []
  let items = [...recommendations]

  if (searchQuery) {
    const q = searchQuery.toLowerCase()
    items = items.filter(
      (row) =>
        row.studentName.toLowerCase().includes(q) ||
        row.nis.toLowerCase().includes(q),
    )
  }

  if (filterClass !== 'all') {
    items = items.filter((row) => row.sourceClassroomName === filterClass)
  }

  if (filterStatus !== 'all') {
    items = items.filter((row) => {
      const decision = decisions.get(row.studentId)
      if (filterStatus === 'approved') return decision?.approved === true
      if (filterStatus === 'declined') return decision?.approved === false
      return true
    })
  }

  return items
}

export function filterDecisionsForClass(
  recommendations: readonly PromotionRecommendationItem[],
  decisions: readonly PromotionStudentDecision[],
  selectedClass: string,
): PromotionStudentDecision[] {
  if (!selectedClass) return []
  const inClass = new Set(
    recommendations
      .filter((rec) => rec.sourceClassroomName === selectedClass)
      .map((rec) => rec.studentId),
  )
  return decisions.filter((item) => inClass.has(item.studentId))
}

export function summarizePromotionDecisions(
  decisions: readonly PromotionStudentDecision[],
): { approved: number; declined: number; total: number } {
  let approved = 0
  let declined = 0
  for (const item of decisions) {
    if (item.approved) approved += 1
    else declined += 1
  }
  return { approved, declined, total: decisions.length }
}

export function areDecisionsReadyToExecute(
  decisions: readonly PromotionStudentDecision[],
): boolean {
  if (decisions.length === 0) return false
  return decisions.every(
    (item) =>
      Boolean(item.targetClassroomId) &&
      (item.approved || Boolean(item.declineReason)),
  )
}

export function buildPromotionPreviewRows(
  decisions: readonly PromotionStudentDecision[],
  recommendations: readonly PromotionRecommendationItem[],
  targetClassrooms: readonly PromotionClassroom[],
): PromotionPreviewRow[] {
  return decisions.map((item) => {
    const rec = recommendations.find((row) => row.studentId === item.studentId)
    const targetName =
      targetClassrooms.find((cls) => cls.id === item.targetClassroomId)?.code ??
      rec?.targetClassroomName ??
      '-'
    return {
      studentId: item.studentId,
      studentName: rec?.studentName ?? '-',
      nis: rec?.nis ?? '-',
      sourceClass: rec?.sourceClassroomName ?? '-',
      targetClass:
        targetName !== '-' ? targetName : (rec?.sourceClassroomName ?? '-'),
      approved: item.approved,
      declineReason: item.declineReason,
    }
  })
}

export function buildPromotionPayload(
  sourceAcademicYearId: string,
  targetAcademicYearId: string,
  decisions: readonly PromotionStudentDecision[],
): PromotionPayload {
  const students: PromotionStudentPayload[] = decisions
    .filter(
      (
        item,
      ): item is PromotionStudentDecision & { targetClassroomId: string } =>
        Boolean(item.targetClassroomId),
    )
    .map((item) => ({
      studentId: item.studentId,
      sourceClassroomId: item.sourceClassroomId,
      targetClassroomId: item.targetClassroomId,
      action: item.approved ? item.action : 'REPEAT',
      declineReason: item.approved ? undefined : item.declineReason,
    }))

  return {
    sourceAcademicYearId,
    targetAcademicYearId,
    students,
  }
}
