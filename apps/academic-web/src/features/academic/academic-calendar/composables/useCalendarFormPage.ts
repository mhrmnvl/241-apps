import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoute, useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useForm } from '@mts241alikhlash/ui/form'
import { academicCalendarTypeApi } from '@/features/academic/academic-calendar-type'
import { useAcademicYears } from '@/features/academic/academic-year'
import { academicCalendarApi } from '../api/academicCalendarApi'
import {
  calendarFormSchema,
  initialCalendarFormValues,
  toCreateCalendarPayload,
  toUpdateCalendarPayload,
} from '../schemas/calendarSchema'
import type {
  CalendarEventData,
  CalendarRange,
  CalendarTypeRef,
} from '../types'
import {
  ACADEMIC_CALENDARS_QUERY_KEY,
  useAcademicCalendarMutations,
} from './useAcademicCalendars'
import { usePublicMark } from '@/features/academic/shared/publicMark'

const CALENDAR_TYPES_QUERY_KEY = [
  'academic',
  'academic-calendar-types',
] as const

export function useCalendarFormPage() {
  const route = useRoute()
  const router = useRouter()
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadCalendarTypes = computed(() =>
    can('academic-calendar-types.read'),
  )
  const canReadAcademicYears = computed(() => can('academic-years.read'))
  const canDelete = computed(() => can('academic-calendars.delete'))

  const eventId = computed(() =>
    typeof route.params.id === 'string' && route.params.id.length > 0
      ? route.params.id
      : null,
  )
  const isEditMode = computed(() => Boolean(eventId.value))
  const selectedQueryDate = computed(() =>
    typeof route.query.date === 'string' ? route.query.date : '',
  )

  const {
    isSaving,
    isDeleting,
    createCalendar,
    updateCalendar,
    deleteCalendar,
  } = useAcademicCalendarMutations()

  const { academicYears } = useAcademicYears()
  const activeAcademicYear = computed(() => findActive(academicYears.value))

  const calendarTypesQuery = useQuery({
    queryKey: CALENDAR_TYPES_QUERY_KEY,
    queryFn: () => academicCalendarTypeApi.list(),
    enabled: canReadCalendarTypes,
  })

  const detailQuery = useQuery({
    queryKey: computed(() => [
      ...ACADEMIC_CALENDARS_QUERY_KEY,
      'detail',
      eventId.value ?? '',
    ]),
    queryFn: () => academicCalendarApi.getById(eventId.value!),
    enabled: computed(() => isEditMode.value && can('academic-calendars.read')),
    initialData: () => {
      if (!eventId.value) return undefined
      const cached = queryClient.getQueryData<CalendarEventData[]>(
        ACADEMIC_CALENDARS_QUERY_KEY,
      )
      return cached?.find((item) => item.id === eventId.value)
    },
  })

  const loadedEvent = computed<CalendarEventData | null>(
    () => detailQuery.data.value ?? null,
  )
  const eventTitle = computed(() => loadedEvent.value?.title ?? '')
  const isLoadingEvent = computed(
    () => isEditMode.value && detailQuery.isLoading.value && !loadedEvent.value,
  )

  const selectableTypes = computed<CalendarTypeRef[]>(() => {
    const activeTypes = (calendarTypesQuery.data.value ?? [])
      .filter((item) => item.isActive)
      .map((item) => ({ id: item.id, name: item.name }))
    const existingType = loadedEvent.value?.type
    if (
      existingType &&
      !activeTypes.some((item) => item.id === existingType.id)
    ) {
      return [existingType, ...activeTypes]
    }
    return activeTypes
  })

  const { values, errors, handleSubmit, resetForm, setFieldValue } = useForm({
    validationSchema: calendarFormSchema,
    initialValues: initialCalendarFormValues(null, {
      selectedDate: selectedQueryDate.value,
      defaultAcademicYearId: activeAcademicYear.value?.id ?? '',
    }),
  })

  const { isChosenByPerson, handleMarkUpdate } = usePublicMark(
    (isPublic) => setFieldValue('isPublic', isPublic, false),
    {
      typeId: () => values.typeId,
      isNewEntry: () => !isEditMode.value,
      isHolidayType: (id) =>
        calendarTypesQuery.data.value?.find((item) => item.id === id)
          ?.isHoliday ?? false,
    },
  )

  const populatedKey = ref<string | null>(null)
  const submitError = ref<string | null>(null)

  watch(
    () => [isEditMode.value, eventId.value, loadedEvent.value] as const,
    ([editing, id, data]) => {
      if (editing) {
        if (!data || populatedKey.value === id) return
        populatedKey.value = id
        resetForm({ values: initialCalendarFormValues(data) })
        return
      }
      if (populatedKey.value === 'create') return
      populatedKey.value = 'create'
      resetForm({
        values: initialCalendarFormValues(null, {
          selectedDate: selectedQueryDate.value,
          defaultAcademicYearId: activeAcademicYear.value?.id ?? '',
        }),
      })
    },
    { immediate: true },
  )

  watch(activeAcademicYear, (year) => {
    if (!isEditMode.value && year && !values.academicYearId) {
      setFieldValue('academicYearId', year.id, false)
    }
  })

  watch(
    () => detailQuery.isError.value,
    (hasError) => {
      if (!hasError || !isEditMode.value) return
      toast.error(
        readServiceError(
          detailQuery.error.value,
          'Gagal memuat detail agenda kalender.',
        ),
      )
      void router.push('/academic/education-calendar/manage')
    },
  )

  const dateRangeValue = computed<CalendarRange>(() => ({
    start: values.startDate,
    end: values.endDate,
  }))

  const dateRangeError = computed(
    () => errors.value.startDate ?? errors.value.endDate,
  )

  function handleRangeUpdate(range: CalendarRange) {
    setFieldValue('startDate', range.start)
    setFieldValue('endDate', range.end)
  }

  const onSubmit = handleSubmit(async (submitted) => {
    submitError.value = null
    if (isEditMode.value && eventId.value) {
      const ok = await updateCalendar(
        eventId.value,
        toUpdateCalendarPayload(submitted, isChosenByPerson.value),
      )
      if (ok) void router.push('/academic/education-calendar/manage')
      return
    }
    const yearId =
      submitted.academicYearId.trim() || activeAcademicYear.value?.id || ''
    if (!yearId) {
      submitError.value =
        'Tahun ajaran aktif tidak tersedia. Pastikan tahun ajaran sudah terdaftar dan akun memiliki izin membaca tahun ajaran.'
      return
    }
    const ok = await createCalendar(toCreateCalendarPayload(submitted, yearId))
    if (ok) void router.push('/academic/education-calendar/manage')
  })

  async function onDelete() {
    if (!eventId.value) return
    const ok = await deleteCalendar(eventId.value)
    if (ok) void router.push('/academic/education-calendar/manage')
  }

  function onCancel() {
    void router.push('/academic/education-calendar/manage')
  }

  return {
    values,
    errors,
    eventTitle,
    isEditMode,
    isLoadingEvent,
    isSaving,
    isDeleting,
    canReadCalendarTypes,
    canReadAcademicYears,
    canDelete,
    selectableTypes,
    dateRangeValue,
    dateRangeError,
    submitError,
    handleRangeUpdate,
    handleMarkUpdate,
    onSubmit,
    onDelete,
    onCancel,
  }
}
