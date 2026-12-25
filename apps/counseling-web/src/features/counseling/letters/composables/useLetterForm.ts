import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { casesService } from '@/features/counseling/cases/services/casesService'
import { incidentsService } from '@/features/counseling/incidents/services/incidentsService'
import { letterSettingsService } from '@/features/counseling/letter-settings/services/letterSettingsService'
import { referencesApi } from '@/features/counseling/references/api/referencesApi'
import { lettersService } from '../services/lettersService'
import type { CreateLetterInput, UpdateLetterInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export function useLetterForm(
  letterId: MaybeRefOrGetter<string>,
  prefillQuery: {
    studentId?: MaybeRefOrGetter<string>
    incidentId?: MaybeRefOrGetter<string>
    caseId?: MaybeRefOrGetter<string>
    activityId?: MaybeRefOrGetter<string>
  } = {},
) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const resolvedId = computed(() => toValue(letterId).trim())
  const isEditing = computed(() => resolvedId.value.length > 0)

  const canReadDashboard = computed(() => can('counseling-dashboard.read'))
  const canReadLetters = computed(() => can('counseling-letters.read'))
  const canReadIncidents = computed(() => can('counseling-incidents.read'))
  const canReadCases = computed(() => can('counseling-cases.read'))
  const canReadActivities = computed(() => can('counseling-activities.read'))

  const detailQuery = useQuery({
    queryKey: queryKeys.letter(resolvedId),
    queryFn: () => lettersService.getById(resolvedId.value),
    enabled: isEditing,
  })

  const settingsQuery = useQuery({
    queryKey: queryKeys.letterSettings,
    queryFn: () => letterSettingsService.getSettings(),
    enabled: canReadLetters,
    staleTime: 5 * 60_000,
  })

  const signersQuery = useQuery({
    queryKey: queryKeys.letterSignersList({ isActive: true }),
    queryFn: () => letterSettingsService.listSigners({ isActive: true }),
    enabled: canReadLetters,
    staleTime: 5 * 60_000,
  })

  const semestersQuery = useQuery({
    queryKey: queryKeys.referencesSemesters,
    queryFn: () => referencesApi.listSemesters(),
    enabled: canReadDashboard,
    staleTime: 5 * 60_000,
  })

  const selectedStudentId = computed(() =>
    (toValue(prefillQuery.studentId) ?? '').trim(),
  )
  const studentContextQuery = useQuery({
    queryKey: queryKeys.referencesStudentContext(selectedStudentId),
    queryFn: () => referencesApi.getStudentContext(selectedStudentId.value),
    enabled: computed(
      () => canReadDashboard.value && selectedStudentId.value.length > 0,
    ),
  })

  const prefillIncidentId = computed(() =>
    (toValue(prefillQuery.incidentId) ?? '').trim(),
  )
  const prefillIncidentQuery = useQuery({
    queryKey: queryKeys.incident(prefillIncidentId),
    queryFn: () => incidentsService.getById(prefillIncidentId.value),
    enabled: computed(
      () =>
        !isEditing.value &&
        canReadIncidents.value &&
        prefillIncidentId.value.length > 0,
    ),
  })

  const prefillCaseId = computed(() =>
    (toValue(prefillQuery.caseId) ?? '').trim(),
  )
  const prefillCaseQuery = useQuery({
    queryKey: queryKeys.case(prefillCaseId),
    queryFn: () => casesService.getById(prefillCaseId.value),
    enabled: computed(
      () =>
        !isEditing.value &&
        canReadCases.value &&
        prefillCaseId.value.length > 0,
    ),
  })

  const prefillActivityId = computed(() =>
    (toValue(prefillQuery.activityId) ?? '').trim(),
  )
  const prefillActivityQuery = useQuery({
    queryKey: queryKeys.activity(prefillActivityId),
    queryFn: () => lettersService.getActivityById(prefillActivityId.value),
    enabled: computed(
      () =>
        !isEditing.value &&
        canReadActivities.value &&
        prefillActivityId.value.length > 0,
    ),
  })

  const activitiesQuery = useQuery({
    queryKey: queryKeys.activitiesOptions,
    queryFn: () =>
      fetchAllPages((page, limit) =>
        lettersService.listActivities({ page, limit }),
      ),
    enabled: canReadActivities,
    staleTime: 5 * 60_000,
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateLetterInput) => lettersService.create(payload),
    onSuccess: async () => {
      toast.success('Draf surat internal berhasil dibuat.')
      await queryClient.invalidateQueries({
        queryKey: queryKeys.letters,
      })
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal membuat draf surat.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateLetterInput }) =>
      lettersService.update(id, data),
    onSuccess: async () => {
      toast.success('Draf surat internal berhasil diperbarui.')
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: queryKeys.letter(resolvedId.value),
        }),
        queryClient.invalidateQueries({ queryKey: queryKeys.letters }),
      ])
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal memperbarui draf surat.'))
    },
  })

  const secondaryError = computed(
    () =>
      settingsQuery.isError.value ||
      signersQuery.isError.value ||
      semestersQuery.isError.value ||
      studentContextQuery.isError.value ||
      prefillIncidentQuery.isError.value ||
      prefillCaseQuery.isError.value ||
      prefillActivityQuery.isError.value ||
      activitiesQuery.isError.value,
  )

  function refetchSecondary() {
    if (settingsQuery.isError.value) void settingsQuery.refetch()
    if (signersQuery.isError.value) void signersQuery.refetch()
    if (semestersQuery.isError.value) void semestersQuery.refetch()
    if (studentContextQuery.isError.value) void studentContextQuery.refetch()
    if (prefillIncidentQuery.isError.value) void prefillIncidentQuery.refetch()
    if (prefillCaseQuery.isError.value) void prefillCaseQuery.refetch()
    if (prefillActivityQuery.isError.value) void prefillActivityQuery.refetch()
    if (activitiesQuery.isError.value) void activitiesQuery.refetch()
  }

  return {
    isEditing,
    detail: computed(() => detailQuery.data.value ?? null),
    detailPending: detailQuery.isPending,
    detailError: detailQuery.isError,
    refetchDetail: detailQuery.refetch,
    settings: computed(() => settingsQuery.data.value ?? null),
    signers: computed(() => signersQuery.data.value ?? []),
    semesters: computed(() => semestersQuery.data.value ?? []),
    studentContext: computed(() => studentContextQuery.data.value ?? null),
    prefillIncident: computed(() => prefillIncidentQuery.data.value ?? null),
    prefillCase: computed(() => prefillCaseQuery.data.value ?? null),
    prefillActivity: computed(() => prefillActivityQuery.data.value ?? null),
    activities: computed(() => activitiesQuery.data.value ?? []),
    canReadActivities,
    secondaryError,
    refetchSecondary,
    createMutation,
    updateMutation,
  }
}
