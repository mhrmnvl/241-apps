import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { academicSettingApi } from '../api/academicSettingApi'
import {
  FALLBACK_PASSING_SCORE,
  PASSING_SCORE_MAX,
  PASSING_SCORE_MIN,
} from '../constants/passing-score'
import { DEFAULT_WEEKLY_HOLIDAY } from '../constants/weekdays'
import type { AcademicSetting, AcademicSettingSavePayload } from '../types'

export const ACADEMIC_SETTING_QUERY_KEY = [
  'academic',
  'academic-settings',
] as const

function sameHolidays(a: readonly number[], b: readonly number[]): boolean {
  const x = [...a].sort((m, n) => m - n)
  const y = [...b].sort((m, n) => m - n)
  return x.length === y.length && x.every((day, i) => day === y[i])
}

export function useAcademicSetting() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canReadSettings = computed(() => can('academic-settings.read'))

  const query = useQuery({
    queryKey: ACADEMIC_SETTING_QUERY_KEY,
    queryFn: () => academicSettingApi.getAcademicSetting(),
    enabled: canReadSettings,
  })

  const weeklyHolidays = computed<number[]>(
    () => query.data.value?.weeklyHolidays ?? [DEFAULT_WEEKLY_HOLIDAY],
  )
  const defaultPassingScore = computed<number>(
    () => query.data.value?.defaultPassingScore ?? FALLBACK_PASSING_SCORE,
  )
  const schoolName = computed<string | null>(
    () => query.data.value?.schoolName ?? null,
  )
  const schoolAddress = computed<string | null>(
    () => query.data.value?.schoolAddress ?? null,
  )

  const draftHolidays = ref<number[]>([...weeklyHolidays.value])
  const draftPassingScore = ref<number>(defaultPassingScore.value)
  const draftSchoolName = ref<string>(schoolName.value ?? '')
  const draftSchoolAddress = ref<string>(schoolAddress.value ?? '')
  const formError = ref<string | null>(null)

  function syncDrafts(saved: AcademicSetting | undefined) {
    if (!saved) return
    draftHolidays.value = [...saved.weeklyHolidays]
    draftPassingScore.value = saved.defaultPassingScore
    draftSchoolName.value = saved.schoolName ?? ''
    draftSchoolAddress.value = saved.schoolAddress ?? ''
  }

  watch(() => query.data.value, syncDrafts, { immediate: true })

  const mutation = useMutation({
    mutationFn: (payload: AcademicSettingSavePayload) =>
      academicSettingApi.updateAcademicSetting(payload),
    onSuccess: (saved) => {
      queryClient.setQueryData(ACADEMIC_SETTING_QUERY_KEY, saved)
      void queryClient.invalidateQueries({
        queryKey: ACADEMIC_SETTING_QUERY_KEY,
      })
      syncDrafts(saved)
    },
  })

  const loading = computed(() => query.isLoading.value)
  const isSaving = computed(() => mutation.isPending.value)
  const loadError = computed(() =>
    query.isError.value
      ? readServiceError(
          query.error.value,
          'Gagal memuat pengaturan akademik.',
        )
      : null,
  )

  const isDirty = computed(
    () =>
      !sameHolidays(draftHolidays.value, weeklyHolidays.value) ||
      draftPassingScore.value !== defaultPassingScore.value ||
      draftSchoolName.value.trim() !== (schoolName.value ?? '') ||
      draftSchoolAddress.value.trim() !== (schoolAddress.value ?? ''),
  )

  const isValid = computed(
    () =>
      Number.isInteger(draftPassingScore.value) &&
      draftPassingScore.value >= PASSING_SCORE_MIN &&
      draftPassingScore.value <= PASSING_SCORE_MAX,
  )

  function toggleHoliday(weekday: number) {
    draftHolidays.value = draftHolidays.value.includes(weekday)
      ? draftHolidays.value.filter((day) => day !== weekday)
      : [...draftHolidays.value, weekday]
  }

  function setPassingScore(score: number) {
    draftPassingScore.value = score
  }

  function reset() {
    formError.value = null
    draftHolidays.value = [...weeklyHolidays.value]
    draftPassingScore.value = defaultPassingScore.value
    draftSchoolName.value = schoolName.value ?? ''
    draftSchoolAddress.value = schoolAddress.value ?? ''
  }

  async function save(): Promise<boolean> {
    formError.value = null
    try {
      await mutation.mutateAsync({
        weeklyHolidays: [...draftHolidays.value],
        defaultPassingScore: draftPassingScore.value,
        schoolName: draftSchoolName.value.trim() || null,
        schoolAddress: draftSchoolAddress.value.trim() || null,
      })
      toast.success('Pengaturan akademik berhasil disimpan.')
      return true
    } catch (error: unknown) {
      const message = readServiceError(
        error,
        'Gagal menyimpan pengaturan akademik.',
      )
      formError.value = message
      toast.error(message)
      return false
    }
  }

  async function refetch() {
    if (!canReadSettings.value) return
    await query.refetch()
  }

  return {
    draftHolidays,
    draftPassingScore,
    draftSchoolName,
    draftSchoolAddress,
    weeklyHolidays,
    defaultPassingScore,
    schoolName,
    schoolAddress,
    loading,
    isSaving,
    loadError,
    formError,
    isDirty,
    isValid,
    toggleHoliday,
    setPassingScore,
    reset,
    save,
    refetch,
  }
}
