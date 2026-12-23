// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import ExamScheduleDocument from './ExamScheduleDocument.vue'
import type { PrintSchedule } from '../types'

vi.mock('@/features/exam-shared/usePackageSubjects', () => ({
  usePackageSubjects: () => ({
    subjectOf: (_id: string | null, title: string | null) => title ?? '-',
  }),
}))

const schedule = (mode: 'ONLINE' | 'OFFLINE'): PrintSchedule => ({
  id: `s-${mode}`,
  activityId: `a-${mode}`,
  category: 'EXAM',
  classroomId: 'cls-1',
  classroomName: 'Kelas VII-A',
  createdAt: '2026-11-24T00:00:00.000Z',
  createdById: 'u1',
  deliveryMode: mode,
  durationMinutes: 75,
  endsAt: '2026-11-24T01:15:00.000Z',
  eventId: 'e1',
  hasSessions: false,
  kind: 'REGULAR',
  makeupOfId: null,
  minSubmitMinutes: 0,
  packageId: null,
  packageTitle: mode === 'ONLINE' ? 'Fiqih' : 'Tafsir',
  semesterId: 'sem-1',
  startsAt: '2026-11-24T00:00:00.000Z',
  status: 'SCHEDULED',
  subjectId: 'sub-1',
  type: 'FINAL',
  updatedAt: '2026-11-24T00:00:00.000Z',
})

describe('ExamScheduleDocument', () => {
  it.each(['ONLINE', 'OFFLINE'] as const)(
    'labels the start and the end of a %s row',
    (mode) => {
      const wrapper = mount(ExamScheduleDocument, {
        props: {
          event: {
            id: 'e1',
            name: 'ASAS',
            startsAt: '2026-11-23T00:00:00.000Z',
            endsAt: '2026-11-28T23:59:59.000Z',
          },
          schedules: [schedule(mode)],
        },
        global: { stubs: { LetterheadKop: true } },
      })

      expect(wrapper.find('td.col-time').text()).toMatch(
        /Mulai \d{2}\.\d{2}\s*Selesai \d{2}\.\d{2}/,
      )
    },
  )
})
