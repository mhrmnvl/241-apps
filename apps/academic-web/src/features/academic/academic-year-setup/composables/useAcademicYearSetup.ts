import { computed, ref, watch, watchEffect } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { toast } from 'vue-sonner'
import { useAcademicYears } from '@/features/academic/academic-year'
import { semesterApi } from '@/features/academic/semester'
import { usePeriodSemesters } from '@/features/academic/shared/useAcademicPeriod'
import { academicYearSetupApi } from '../api/academicYearSetupApi'
import { setupSteps } from '../logic/setupSteps'
import { setupKeys } from '../queryKeys'
import type { Part, Step } from '../types'

export function useAcademicYearSetup() {
  const { can } = useRoleGuard()
  const client = useQueryClient()
  const years = useAcademicYears()
  const { semesters } = usePeriodSemesters()
  const sourceId = useQueryState('sourceAcademicYearId', queryString())
  const targetId = useQueryState('targetAcademicYearId', queryString())
  const ordered = computed(() =>
    [...years.academicYears.value].sort((a, b) => b.startYear - a.startYear),
  )
  const latest = computed(() => ordered.value[0])
  const source = computed(() =>
    ordered.value.find((year) => year.id === sourceId.value),
  )
  const target = computed(() =>
    ordered.value.find((year) => year.id === targetId.value),
  )
  const options = computed(() =>
    ordered.value.map((year) => ({ value: year.id, label: year.name })),
  )
  const canRead = computed(() => can('academic-years.read'))
  watchEffect(() => {
    if (!canRead.value || ordered.value.length < 2) return
    const to = target.value ?? latest.value
    if (!to) return
    targetId.value = to.id
    if (!source.value || sourceId.value === to.id) {
      sourceId.value =
        ordered.value.find((year) => year.startYear < to.startYear)?.id ?? ''
    }
  })
  const status = useQuery({
    queryKey: computed(() =>
      setupKeys.progress(targetId.value, sourceId.value),
    ),
    queryFn: ({ queryKey: [, , id, from] }) =>
      academicYearSetupApi.status(id, from),
    enabled: computed(
      () =>
        canRead.value &&
        !!source.value &&
        !!target.value &&
        sourceId.value !== targetId.value,
    ),
  })
  const steps = computed(() =>
    status.data.value && target.value
      ? setupSteps(
          status.data.value,
          target.value.isActive,
          target.value.id,
          semesters.value.find((s) => s.academicYearId === targetId.value)?.id,
        )
      : [],
  )
  function canCopy(part: Step['part']) {
    switch (part) {
      case 'CLASSROOMS':
      case 'HOMEROOM_TEACHERS':
        return can('classrooms.create')
      case 'CURRICULA':
        return (
          can('curricula.create') &&
          can('curriculum-subjects.create') &&
          can('curricula.update')
        )
      case 'TEACHING_ASSIGNMENTS':
        return can('teaching-assignments.create')
      case 'SCHEDULES':
        return can('schedules.update')
      default:
        return false
    }
  }

  const refresh = () =>
    client.invalidateQueries({ queryKey: setupKeys.academic })
  const classes = useMutation({
    mutationFn: semesterApi.copyClassrooms,
    onSuccess: ({ created, skipped }) => {
      toast.success(`${created} kelas berhasil disalin, ${skipped} dilewati.`)
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal menyalin kelas.'))
    },
    onSettled: refresh,
  })
  const selection = ref<{ title: string; part: Part }>()
  const copy = useMutation({
    mutationFn: ({
      id,
      sourceAcademicYearId,
      part,
      isPreview,
    }: {
      id: string
      sourceAcademicYearId: string
      part: Part
      isPreview: boolean
    }) =>
      academicYearSetupApi.copy(id, { sourceAcademicYearId, part, isPreview }),
    onSettled: (_, __, input) => (input.isPreview ? undefined : refresh()),
  })
  const pending = computed(
    () => classes.isPending.value || copy.isPending.value,
  )
  const saved = computed(
    () => copy.isSuccess.value && !copy.variables.value?.isPreview,
  )
  const error = computed(() =>
    copy.error.value
      ? readServiceError(copy.error.value, 'Gagal menyalin data.')
      : '',
  )
  function close() {
    selection.value = undefined
    copy.reset()
  }
  watch([sourceId, targetId], close)
  function run(isPreview: boolean) {
    if (pending.value || !selection.value || !canCopy(selection.value.part))
      return
    if (!isPreview && (saved.value || !copy.data.value?.created)) return
    copy.mutate({
      id: targetId.value,
      sourceAcademicYearId: sourceId.value,
      part: selection.value.part,
      isPreview,
    })
  }
  function start(step: Step) {
    if (!step.part || !canCopy(step.part) || step.blocker || pending.value)
      return
    if (step.part === 'CLASSROOMS') {
      classes.mutate({
        sourceAcademicYearId: sourceId.value,
        targetAcademicYearId: targetId.value,
      })
    } else {
      selection.value = { title: step.title, part: step.part }
      run(true)
    }
  }
  return {
    years,
    latest,
    canRead,
    options,
    sourceId,
    targetId,
    source,
    target,
    status,
    steps,
    canCopy,
    pending,
    selection,
    saved,
    error,
    result: copy.data,
    close,
    run,
    start,
  }
}
