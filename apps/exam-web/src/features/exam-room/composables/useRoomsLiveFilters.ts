import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, ref, watch, type ComputedRef, type Ref } from 'vue'
import {
  compareClassroom,
  compareGrade,
  gradeOfClassroom,
} from '@/features/exam-shared/classroomName'
import type { RoomMonitorParticipant } from '../types'
import type { LiveRoom } from './useAllRoomsMonitor'

export const LIVE_ALL = 'ALL'

export interface LiveFilterField {
  key: string
  label: string
  value: string
  allLabel: string
  set: (value: string) => void
  options: { value: string; label: string }[]
}

export function useRoomsLiveFilters(options: {
  sortedRooms: ComputedRef<LiveRoom[]>
  allParticipants: ComputedRef<RoomMonitorParticipant[]>
  roomByStudent: ComputedRef<Map<string, LiveRoom['room']>>
  loading: Ref<boolean>
  eventId: ComputedRef<string | null>
}) {
  const roomFilter = ref(LIVE_ALL)
  const gradeFilter = ref(LIVE_ALL)
  const classFilter = ref(LIVE_ALL)
  const search = ref('')
  const filterOpen = ref(false)
  const participantPage = ref(1)
  const participantPageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const gradeOptions = computed(() =>
    [
      ...new Set(
        options.allParticipants.value.map((row) =>
          gradeOfClassroom(row.classroomName ?? null),
        ),
      ),
    ]
      .filter((grade) => grade !== '-')
      .sort(compareGrade),
  )

  const classOptions = computed(() =>
    [
      ...new Set(
        options.allParticipants.value
          .filter(
            (row) =>
              gradeFilter.value === LIVE_ALL ||
              gradeOfClassroom(row.classroomName ?? null) === gradeFilter.value,
          )
          .map((row) => row.classroomName ?? ''),
      ),
    ]
      .filter((name) => name !== '')
      .sort(compareClassroom),
  )

  function setGrade(value: string) {
    gradeFilter.value = value
    if (
      classFilter.value !== LIVE_ALL &&
      gradeOfClassroom(classFilter.value) !== value &&
      value !== LIVE_ALL
    ) {
      classFilter.value = LIVE_ALL
    }
  }

  const filterFields = computed<LiveFilterField[]>(() => [
    {
      key: 'room',
      label: 'Ruang',
      value: roomFilter.value,
      allLabel: 'Semua',
      set: (value) => {
        roomFilter.value = value
      },
      options: options.sortedRooms.value.map((live) => ({
        value: live.room.id,
        label: live.room.name,
      })),
    },
    {
      key: 'grade',
      label: 'Tingkat',
      value: gradeFilter.value,
      allLabel: 'Semua',
      set: setGrade,
      options: gradeOptions.value.map((grade) => ({
        value: grade,
        label: gradeText(grade),
      })),
    },
    {
      key: 'class',
      label: 'Kelas',
      value: classFilter.value,
      allLabel: 'Semua',
      set: (value) => {
        classFilter.value = value
      },
      options: classOptions.value.map((name) => ({ value: name, label: name })),
    },
  ])

  const activeFilters = computed(
    () =>
      [roomFilter.value, gradeFilter.value, classFilter.value].filter(
        (value) => value !== LIVE_ALL,
      ).length,
  )

  function resetFilters() {
    roomFilter.value = LIVE_ALL
    gradeFilter.value = LIVE_ALL
    classFilter.value = LIVE_ALL
  }

  const filteredParticipants = computed(() => {
    const needle = search.value.trim().toLowerCase()
    return options.allParticipants.value.filter((row) => {
      if (
        roomFilter.value !== LIVE_ALL &&
        options.roomByStudent.value.get(row.studentId)?.id !== roomFilter.value
      ) {
        return false
      }
      if (
        gradeFilter.value !== LIVE_ALL &&
        gradeOfClassroom(row.classroomName ?? null) !== gradeFilter.value
      ) {
        return false
      }
      if (
        classFilter.value !== LIVE_ALL &&
        row.classroomName !== classFilter.value
      ) {
        return false
      }
      if (needle === '') return true
      return (
        (row.studentName ?? '').toLowerCase().includes(needle) ||
        (row.nis ?? '').toLowerCase().includes(needle) ||
        (row.participantNumber ?? '').toLowerCase().includes(needle)
      )
    })
  })

  const paginatedParticipants = computed(() => {
    const startIndex = (participantPage.value - 1) * participantPageSize.value
    return filteredParticipants.value.slice(
      startIndex,
      startIndex + participantPageSize.value,
    )
  })

  watch(
    [search, roomFilter, gradeFilter, classFilter, options.eventId],
    () => {
      participantPage.value = 1
    },
    { flush: 'sync' },
  )

  watch([filteredParticipants, options.loading], () => {
    if (options.loading.value) return
    const lastPage = Math.max(
      1,
      Math.ceil(filteredParticipants.value.length / participantPageSize.value),
    )
    if (participantPage.value > lastPage) participantPage.value = lastPage
  })

  return {
    search,
    filterOpen,
    participantPage,
    participantPageSize,
    filterFields,
    activeFilters,
    resetFilters,
    filteredParticipants,
    paginatedParticipants,
  }
}
