// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicInfoApi } from '../api/academicInfoApi'
import type {
  AcademicCalendarItem,
  MySchedulesResponse,
  TimeSlotItem,
} from '../api/academicInfoApi'
import { useAcademicInfo } from './useAcademicInfo'

function makeCalendar(
  overrides: Partial<AcademicCalendarItem> & { id: string; title: string },
): AcademicCalendarItem {
  return {
    academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
    academicYearId: 'ay-1',
    classrooms: [],
    isPublic: false,
    description: null,
    startDate: '2026-08-18',
    endDate: '2026-08-18',
    startTime: null,
    endTime: null,
    semester: null,
    semesterId: null,
    type: { id: 'type-1', name: 'Kegiatan' },
    typeId: 'type-1',
    ...overrides,
  }
}

function makeSchedule(overrides: {
  id: string
  day: MySchedulesResponse['classroom'][number]['day']
  timeSlotId: string
  order: number
  startTime: string
  endTime: string
  subjectName: string
  teacherName?: string | null
  classroomCode?: string
}): MySchedulesResponse['classroom'][number] {
  return {
    id: overrides.id,
    day: overrides.day,
    room: null,
    teachingAssignmentId: `ta-${overrides.id}`,
    timeSlotId: overrides.timeSlotId,
    timeSlot: {
      id: overrides.timeSlotId,
      name: `Jam ${overrides.order}`,
      order: overrides.order,
      startTime: overrides.startTime,
      endTime: overrides.endTime,
      typeId: 'ts-type-1',
    },
    teachingAssignment: {
      id: `ta-${overrides.id}`,
      classroomId: 'cls-1',
      employeeId: 'emp-1',
      semesterId: 'sem-1',
      subjectId: `sub-${overrides.id}`,
      classroom: {
        id: 'cls-1',
        academicYearId: 'ay-1',
        capacity: 30,
        code: overrides.classroomCode ?? '7A',
        name: overrides.classroomCode ?? '7A',
        gradeId: 'grade-1',
        grade: { id: 'grade-1', name: 'VII', level: 7, isActive: true },
      },
      subject: {
        id: `sub-${overrides.id}`,
        name: overrides.subjectName,
        code: 'MP',
      },
      employee: overrides.teacherName
        ? {
            id: 'emp-1',
            userId: 'usr-1',
            nip: null,
            user: {
              id: 'usr-1',
              username: 'guru1',
              isActive: true,
              profile: { name: overrides.teacherName },
            },
          }
        : null,
    },
  }
}

function makeTimeSlot(
  id: string,
  order: number,
  isLesson: boolean,
): TimeSlotItem {
  return {
    id,
    name: `Slot ${order}`,
    order,
    startTime: '07:00',
    endTime: '07:45',
    typeId: isLesson ? 'type-lesson' : 'type-break',
    type: {
      id: isLesson ? 'type-lesson' : 'type-break',
      code: isLesson ? 'LESSON' : 'BREAK',
      name: isLesson ? 'Pelajaran' : 'Istirahat',
      isLesson,
      defaultDurationMinutes: 45,
      days: [
        'MONDAY',
        'TUESDAY',
        'WEDNESDAY',
        'THURSDAY',
        'FRIDAY',
        'SATURDAY',
      ],
    },
  }
}

function mountComposable(permissions: string[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'user-1',
    username: 'tester',
    isActive: true,
    name: 'Pengguna Uji',
    roles: [],
    permissions,
  })

  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
    },
  })

  let state: ReturnType<typeof useAcademicInfo> | undefined
  const Host = defineComponent({
    setup() {
      state = useAcademicInfo()
      return {}
    },
    template: '<div />',
  })

  const wrapper = mount(Host, {
    global: {
      plugins: [pinia, [VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, state: state! }
}

describe('useAcademicInfo', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.setSystemTime(new Date('2026-08-17T22:30:00+07:00'))
    vi.restoreAllMocks()
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('formats Rust HH:MM calendar times as display clocks, keeps today events, and caps upcoming events to 5', async () => {
    vi.spyOn(academicInfoApi, 'getCalendars').mockResolvedValue([
      makeCalendar({
        id: 'past',
        title: 'Agenda Lampau',
        startDate: '2026-08-15',
        endDate: '2026-08-16',
      }),
      makeCalendar({
        id: 'ev-6',
        title: 'Agenda Keenam',
        startDate: '2026-08-25',
        endDate: '2026-08-25',
      }),
      makeCalendar({
        id: 'ev-today',
        title: 'Upacara Kemerdekaan',
        startDate: '2026-08-17',
        endDate: '2026-08-17',
        startTime: '07:30',
        endTime: '09:00',
      }),
      makeCalendar({
        id: 'ev-2',
        title: 'Rapat Guru',
        startDate: '2026-08-18',
        endDate: '2026-08-18',
        startTime: '10:00:00',
        endTime: '11:30:00',
      }),
      makeCalendar({
        id: 'ev-3',
        title: 'Lomba Pidato',
        startDate: '2026-08-19',
        endDate: '2026-08-20',
      }),
      makeCalendar({
        id: 'ev-4',
        title: 'Bakti Sosial',
        startDate: '2026-08-21',
        endDate: '2026-08-21',
      }),
      makeCalendar({
        id: 'ev-5',
        title: 'Evaluasi Pekan',
        startDate: '2026-08-22',
        endDate: '2026-08-22',
      }),
    ])
    const getSchedulesSpy = vi
      .spyOn(academicInfoApi, 'getMySchedules')
      .mockResolvedValue({ classroom: [], teaching: [] })
    const getTimeSlotsSpy = vi
      .spyOn(academicInfoApi, 'getTimeSlots')
      .mockResolvedValue([])

    const { state } = mountComposable(['academic-calendars.read'])
    await flushPromises()

    expect(state.todayLabel).toBe('Senin')
    expect(getSchedulesSpy).not.toHaveBeenCalled()
    expect(getTimeSlotsSpy).not.toHaveBeenCalled()
    expect(state.isLoadingSchedule.value).toBe(false)
    expect(state.todayLessons.value).toEqual([])

    expect(state.upcomingEvents.value).toHaveLength(5)
    expect(state.upcomingEvents.value.map((e) => e.id)).toEqual([
      'ev-today',
      'ev-2',
      'ev-3',
      'ev-4',
      'ev-5',
    ])
    expect(state.upcomingEvents.value[0]?.startTime).toBe('07.30')
    expect(state.upcomingEvents.value[0]?.endTime).toBe('09.00')
    expect(state.upcomingEvents.value[1]?.startTime).toBe('10.00')
    expect(state.upcomingEvents.value[1]?.endTime).toBe('11.30')
  })

  it('loads today lessons sorted by timeSlot order and excludes non-lesson slots when permitted', async () => {
    vi.spyOn(academicInfoApi, 'getCalendars').mockResolvedValue([])
    vi.spyOn(academicInfoApi, 'getMySchedules').mockResolvedValue({
      classroom: [
        makeSchedule({
          id: 's-2',
          day: 'MONDAY',
          timeSlotId: 'ts-2',
          order: 2,
          startTime: '07:45:00',
          endTime: '08:30:00',
          subjectName: 'Matematika',
          teacherName: 'Ustadz Ahmad',
        }),
        makeSchedule({
          id: 's-tue',
          day: 'TUESDAY',
          timeSlotId: 'ts-1',
          order: 1,
          startTime: '07:00',
          endTime: '07:45',
          subjectName: 'IPA',
          teacherName: 'Ustadzah Siti',
        }),
        makeSchedule({
          id: 's-break',
          day: 'MONDAY',
          timeSlotId: 'ts-break',
          order: 3,
          startTime: '08:30',
          endTime: '09:00',
          subjectName: 'Istirahat',
        }),
      ],
      teaching: [
        makeSchedule({
          id: 's-1',
          day: 'MONDAY',
          timeSlotId: 'ts-1',
          order: 1,
          startTime: '07:00',
          endTime: '07:45',
          subjectName: 'Bahasa Arab',
          teacherName: 'Ustadz Budi',
          classroomCode: '8B',
        }),
      ],
    })
    vi.spyOn(academicInfoApi, 'getTimeSlots').mockResolvedValue([
      makeTimeSlot('ts-1', 1, true),
      makeTimeSlot('ts-2', 2, true),
      makeTimeSlot('ts-break', 3, false),
    ])

    const { state } = mountComposable([
      'academic-calendars.read',
      'schedules.read-own',
      'time-slots.read',
    ])
    await flushPromises()

    expect(state.todayLessons.value).toHaveLength(2)
    expect(state.todayLessons.value.map((row) => row.subjectName)).toEqual([
      'Bahasa Arab',
      'Matematika',
    ])
    expect(state.todayLessons.value[0]?.startTime).toBe('07.00')
    expect(state.todayLessons.value[0]?.endTime).toBe('07.45')
    expect(state.todayLessons.value[1]?.startTime).toBe('07.45')
    expect(state.todayLessons.value[1]?.endTime).toBe('08.30')
  })

  it('derives today lessons from /schedules/me without calling /time-slots when lacking time-slots.read', async () => {
    vi.spyOn(academicInfoApi, 'getCalendars').mockResolvedValue([])
    vi.spyOn(academicInfoApi, 'getMySchedules').mockResolvedValue({
      classroom: [
        makeSchedule({
          id: 's-1',
          day: 'MONDAY',
          timeSlotId: 'ts-1',
          order: 1,
          startTime: '07:00',
          endTime: '07:45',
          subjectName: 'Fiqih',
          teacherName: null,
        }),
      ],
      teaching: [],
    })
    const getTimeSlotsSpy = vi
      .spyOn(academicInfoApi, 'getTimeSlots')
      .mockResolvedValue([])

    const { state } = mountComposable([
      'academic-calendars.read',
      'schedules.read-own',
    ])
    await flushPromises()

    expect(getTimeSlotsSpy).not.toHaveBeenCalled()
    expect(state.todayLessons.value).toHaveLength(1)
    expect(state.todayLessons.value[0]?.subjectName).toBe('Fiqih')
    expect(state.todayLessons.value[0]?.subtitle).toBe('Guru belum diatur')
  })
})
