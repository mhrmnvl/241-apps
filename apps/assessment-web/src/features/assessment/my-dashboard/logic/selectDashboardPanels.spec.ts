import { describe, expect, it } from 'vitest'
import { selectDashboardPanels } from './selectDashboardPanels'
import type { MyDashboard } from '../types'

const baseDashboard: MyDashboard = {
  semester: { id: 's1', name: 'Ganjil' },
  today: { date: '2026-12-14', isWeeklyHoliday: false },
  student: null,
  employee: null,
}

describe('selectDashboardPanels', () => {
  it('returns institution panel when institution view is active and empty when null', () => {
    expect(selectDashboardPanels(baseDashboard, true)).toEqual([
      { value: 'institution', label: 'Sekolah' },
    ])
    expect(selectDashboardPanels(null, false)).toEqual([])
  })

  it('returns student and employee panels matching populated payloads', () => {
    const both: MyDashboard = {
      ...baseDashboard,
      student: {
        classroom: null,
        todayLessons: [],
        attendance: { present: 0, absent: 0, late: 0, excused: 0, sick: 0 },
        latestScores: [],
        latestReportCard: null,
      },
      employee: {
        todayLessons: [],
        load: { classroomCount: 1, subjectCount: 1 },
        supervisedClassrooms: [],
        ungradedAssessments: [],
        ungradedTotal: 0,
        unsubmittedCount: 0,
      },
    }

    expect(selectDashboardPanels(both, false)).toEqual([
      { value: 'student', label: 'Siswa' },
      { value: 'employee', label: 'Guru' },
    ])
  })
})
