import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { computed, ref, watch } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { toValue } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { incidentsService } from '@/features/counseling/incidents/services/incidentsService'
import type { LetterDetail } from '../types'

export function useLinkIncidentEvidence(
  open: MaybeRefOrGetter<boolean>,
  letter: MaybeRefOrGetter<LetterDetail>,
) {
  const { hasPermission } = useAuthSession()
  const canReadIncidents = computed(() =>
    hasPermission('counseling-incidents.read'),
  )

  const allowedStudentIds = computed(() => {
    const current = toValue(letter)
    if (current.subjectKind !== 'STUDENT') return []
    const ids = new Set<string>()
    if (current.studentId) ids.add(current.studentId)
    for (const subj of current.subjects) {
      if (subj.studentId) ids.add(subj.studentId)
    }
    return [...ids]
  })

  const selectedIncidentId = ref('')
  const selectedEvidenceId = ref('')
  const label = ref('')
  const includeInPrint = ref(true)

  const incidentsQuery = useQuery({
    queryKey: [
      'counseling',
      'incidents-for-letter-link',
      () => toValue(letter).id,
      allowedStudentIds,
    ],
    queryFn: async () => {
      const lists = await Promise.all(
        allowedStudentIds.value.map((studentId) =>
          fetchAllPages((page, limit) =>
            incidentsService.list({ studentId, page, limit }),
          ),
        ),
      )
      return lists.flat()
    },
    enabled: computed(
      () =>
        Boolean(toValue(open)) &&
        canReadIncidents.value &&
        allowedStudentIds.value.length > 0,
    ),
  })

  const scopedIncidents = computed(() =>
    (incidentsQuery.data.value ?? []).filter((item) =>
      allowedStudentIds.value.includes(item.studentId),
    ),
  )

  function pickDefaultIncident(
    list: readonly { id: string; evidenceCount: number }[],
  ) {
    return (
      toValue(letter).incidentId ||
      list.find((i) => i.evidenceCount > 0)?.id ||
      list[0]?.id ||
      ''
    )
  }

  watch(
    () => [Boolean(toValue(open)), scopedIncidents.value] as const,
    ([isOpen, list], prev) => {
      const wasOpen = prev?.[0] ?? false
      if (!isOpen) return
      if (!wasOpen) {
        selectedEvidenceId.value = ''
        label.value = ''
        includeInPrint.value = true
        selectedIncidentId.value = pickDefaultIncident(list)
        return
      }
      if (!selectedIncidentId.value) {
        selectedIncidentId.value = pickDefaultIncident(list)
      }
    },
    { immediate: true },
  )

  const incidentDetailQuery = useQuery({
    queryKey: ['counseling', 'incident', selectedIncidentId],
    queryFn: () => incidentsService.getById(selectedIncidentId.value),
    enabled: computed(
      () =>
        Boolean(toValue(open)) &&
        canReadIncidents.value &&
        selectedIncidentId.value.trim().length > 0,
    ),
  })

  const linkedEvidenceIds = computed(
    () =>
      new Set(
        toValue(letter)
          .attachments.map((a) => a.sourceIncidentEvidenceId)
          .filter((id): id is string => Boolean(id)),
      ),
  )

  return {
    canReadIncidents,
    allowedStudentIds,
    selectedIncidentId,
    selectedEvidenceId,
    label,
    includeInPrint,
    incidentsQuery,
    scopedIncidents,
    incidentDetailQuery,
    evidences: computed(() => incidentDetailQuery.data.value?.evidences ?? []),
    linkedEvidenceIds,
    hasQueryError: computed(
      () => incidentsQuery.isError.value || incidentDetailQuery.isError.value,
    ),
  }
}
