import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import {
  ASSESSMENT_TYPE_ORDER,
  isAssessmentType,
} from '@/features/assessment/assessment-item/constants/category'
import { loadFailure } from '@/shared/api/loadFailure'
import { studentScoreApi } from '../api/studentScoreApi'
import { studentScoreQueryKeys } from '../queryKeys'

export function useMyScoresQuery() {
  const query = useQuery({
    queryKey: studentScoreQueryKeys.my(),
    queryFn: () => studentScoreApi.listMyScores(),
  })

  const sortedRows = computed(() =>
    [...(query.data.value ?? [])].sort((a, b) => {
      const subjectA = a.assessmentItem?.teachingAssignment?.subject?.name ?? ''
      const subjectB = b.assessmentItem?.teachingAssignment?.subject?.name ?? ''
      const compareSubject = subjectA.localeCompare(subjectB, 'id')
      if (compareSubject !== 0) return compareSubject

      const typeA = a.assessmentItem?.type ?? ''
      const typeB = b.assessmentItem?.type ?? ''
      const orderA = isAssessmentType(typeA) ? ASSESSMENT_TYPE_ORDER[typeA] : 99
      const orderB = isAssessmentType(typeB) ? ASSESSMENT_TYPE_ORDER[typeB] : 99
      if (orderA !== orderB) return orderA - orderB

      const itemA = a.assessmentItem?.name ?? ''
      const itemB = b.assessmentItem?.name ?? ''
      return itemA.localeCompare(itemB, 'id')
    }),
  )

  return {
    failure: loadFailure(query),
    rows: sortedRows,
    loading: query.isPending,
    refetch: query.refetch,
  }
}
