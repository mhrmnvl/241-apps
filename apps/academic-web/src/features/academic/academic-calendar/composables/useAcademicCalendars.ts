import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { toTimeInput } from '@mts241alikhlash/web-shared/utils/format'
import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { academicCalendarApi } from '../api/academicCalendarApi'
import type {
  CalendarCreatePayload,
  CalendarEventData,
  CalendarUpdatePayload,
} from '../types'

export const ACADEMIC_CALENDARS_QUERY_KEY = ['academic', 'calendars'] as const
const ACADEMIC_INFO_CALENDARS_KEY = ['academic', 'info', 'calendars'] as const

function toLocalYYYYMMDD(date: Date): string {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

export function useAcademicCalendarMutations() {
  const queryClient = useQueryClient()

  function invalidate() {
    void queryClient.invalidateQueries({
      queryKey: ACADEMIC_CALENDARS_QUERY_KEY,
    })
    void queryClient.invalidateQueries({
      queryKey: ACADEMIC_INFO_CALENDARS_KEY,
    })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CalendarCreatePayload) =>
      academicCalendarApi.create(payload),
    onSuccess: invalidate,
  })

  const updateMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: CalendarUpdatePayload
    }) => academicCalendarApi.update(id, payload),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => academicCalendarApi.remove(id),
    onSuccess: invalidate,
  })

  const deleteBulkMutation = useMutation({
    mutationFn: (ids: string[]) => academicCalendarApi.removeBulk(ids),
    onSuccess: invalidate,
  })

  const setPublicMutation = useMutation({
    mutationFn: ({ ids, isPublic }: { ids: string[]; isPublic: boolean }) =>
      academicCalendarApi.setPublic(ids, isPublic),
    onSuccess: invalidate,
  })

  async function createCalendar(
    payload: CalendarCreatePayload,
  ): Promise<boolean> {
    try {
      await createMutation.mutateAsync(payload)
      toast.success('Kegiatan berhasil ditambahkan.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan kegiatan.'))
      return false
    }
  }

  async function updateCalendar(
    id: string,
    payload: CalendarUpdatePayload,
  ): Promise<boolean> {
    try {
      await updateMutation.mutateAsync({ id, payload })
      toast.success('Kegiatan berhasil diperbarui.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan kegiatan.'))
      return false
    }
  }

  async function deleteCalendar(id: string): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Agenda kalender berhasil dihapus.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menghapus agenda kalender.'))
      return false
    }
  }

  async function deleteBulkCalendars(ids: string[]): Promise<boolean> {
    if (ids.length === 0) return false
    try {
      await deleteBulkMutation.mutateAsync(ids)
      toast.success(`${ids.length} agenda kalender berhasil dihapus.`)
      return true
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Terjadi kesalahan saat penghapusan massal.'),
      )
      return false
    }
  }

  async function setCalendarsPublic(
    ids: string[],
    isPublic: boolean,
  ): Promise<boolean> {
    try {
      await setPublicMutation.mutateAsync({ ids, isPublic })
      toast.success(
        isPublic
          ? `${ids.length} agenda tampil di situs madrasah.`
          : `${ids.length} agenda tidak lagi tampil di situs madrasah.`,
      )
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan tanda situs.'))
      return false
    }
  }

  return {
    isSaving: computed(
      () => createMutation.isPending.value || updateMutation.isPending.value,
    ),
    isDeleting: computed(() => deleteMutation.isPending.value),
    isDeletingBulk: computed(() => deleteBulkMutation.isPending.value),
    isMarking: computed(() => setPublicMutation.isPending.value),
    createCalendar,
    updateCalendar,
    deleteCalendar,
    deleteBulkCalendars,
    setCalendarsPublic,
  }
}

export function useAcademicCalendars(
  isPublic: MaybeRefOrGetter<boolean | undefined> = undefined,
) {
  const { can } = useRoleGuard()
  const mutations = useAcademicCalendarMutations()

  const canRead = computed(() => can('academic-calendars.read'))
  const canCreate = computed(() => can('academic-calendars.create'))
  const canUpdate = computed(() => can('academic-calendars.update'))
  const canDelete = computed(() => can('academic-calendars.delete'))

  const query = useQuery({
    queryKey: computed(() => {
      const mark = toValue(isPublic)
      return mark === undefined
        ? ACADEMIC_CALENDARS_QUERY_KEY
        : [...ACADEMIC_CALENDARS_QUERY_KEY, 'list', { isPublic: mark }]
    }),
    queryFn: () => {
      const mark = toValue(isPublic)
      return academicCalendarApi.list(
        mark === undefined ? undefined : { isPublic: mark },
      )
    },
    enabled: canRead,
  })

  const events = computed<CalendarEventData[]>(() => query.data.value ?? [])

  const todayEvents = computed<CalendarEventData[]>(() => {
    const todayIso = toLocalYYYYMMDD(new Date())
    return events.value.filter((event) => {
      const start = event.startDate.slice(0, 10)
      const end = event.endDate.slice(0, 10)
      return start <= todayIso && end >= todayIso
    })
  })

  const upcomingEvents = computed<CalendarEventData[]>(() => {
    const todayIso = toLocalYYYYMMDD(new Date())
    return events.value
      .filter((event) => event.startDate.slice(0, 10) > todayIso)
      .sort((a, b) => {
        const diff = a.startDate
          .slice(0, 10)
          .localeCompare(b.startDate.slice(0, 10))
        if (diff !== 0) return diff
        return toTimeInput(a.startTime).localeCompare(toTimeInput(b.startTime))
      })
      .slice(0, 5)
  })

  return {
    events,
    todayEvents,
    upcomingEvents,
    canRead,
    canCreate,
    canUpdate,
    canDelete,
    isLoading: computed(() => query.isPending.value && canRead.value),
    isError: computed(() => query.isError.value),
    isFetching: computed(() => query.isFetching.value),
    errorMessage: computed(() =>
      query.isError.value
        ? readServiceError(
            query.error.value,
            'Gagal memuat data kalender pendidikan.',
          )
        : null,
    ),
    refetch: () => query.refetch(),
    ...mutations,
  }
}
