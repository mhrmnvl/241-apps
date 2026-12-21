import { describe, expect, it, vi } from 'vitest'
import type { VNode } from 'vue'
import {
  buildGradingScheduleColumns,
  buildGradingSessionColumns,
} from './gradingColumns'
import type { GradingSchedule, GradingSessionRow } from '../types'

const schedule: GradingSchedule = {
  id: 's1',
  title: 'ASTS Matematika',
  packageId: 'p1',
  durationMinutes: 90,
  kind: 'REGULAR',
  makeupOfId: null,
  subjectId: 'sub',
  classroomId: 'c1',
  classroomName: 'VII A',
  semesterId: 'sem',
  type: 'MIDTERM',
  category: 'EXAM',
  startsAt: '2026-11-02T01:00:00.000Z',
  endsAt: '2026-11-02T04:00:00.000Z',
  sessions: 30,
  awaitingGrading: 4,
  graded: 20,
}

const session = (
  overrides: Partial<GradingSessionRow> = {},
): GradingSessionRow => ({
  sessionId: 'x1',
  studentId: 'st1',
  studentName: 'Ahmad Fauzi',
  studentNis: '2024001',
  participantNumber: '26-0001',
  status: 'SUBMITTED',
  submittedAt: '2026-11-02T03:00:00.000Z',
  rawScore: null,
  maxScore: null,
  awaitingGrading: true,
  violationCount: 0,
  publication: null,
  makeup: false,
  ...overrides,
})

type Cell<T> = (ctx: { row: { original: T } }) => unknown

describe('grading columns', () => {
  it('counts the students of an exam and those waiting for a grade', () => {
    const built = buildGradingScheduleColumns({ onOpen: vi.fn() })
    const text = (id: string) =>
      (
        built.find((column) => column.id === id)!.meta as {
          mobileValue: (row: GradingSchedule) => string
        }
      ).mobileValue(schedule)

    expect(text('sessions')).toBe('30')
    expect(text('awaiting')).toBe('4')
    expect(text('graded')).toBe('20')
    expect(text('classroom')).toBe('VII A')
    expect(text('type')).toBe('ASTS')
  })

  describe('makeups', () => {
    const makeup: GradingSchedule = { ...schedule, id: 'm1', kind: 'MAKEUP' }
    const actions = (
      options: Partial<Parameters<typeof buildGradingScheduleColumns>[0]>,
      row: GradingSchedule,
    ) =>
      (
        buildGradingScheduleColumns({ onOpen: vi.fn(), ...options }).find(
          (column) => column.id === 'actions',
        )!.cell as Cell<GradingSchedule>
      )({ row: { original: row } }) as VNode

    it('keeps one Buka button when nothing else is offered', () => {
      expect(actions({}, schedule).props).toMatchObject({ viewLabel: 'Buka' })
    })

    it('offers Susulan on a regular exam and Peserta on a makeup, only with the permission', () => {
      const labels = (
        options: Partial<Parameters<typeof buildGradingScheduleColumns>[0]>,
        row: GradingSchedule,
      ) =>
        (
          (actions(options, row).props as { items?: { label: string }[] })
            .items ?? []
        ).map((item) => item.label)

      expect(labels({ canParticipants: true }, makeup)).toEqual(['Peserta'])
      expect(labels({ canParticipants: true }, schedule)).toEqual([])
      expect(labels({ canAdjustKey: true }, schedule)).toEqual(['Ralat kunci'])
      expect(
        labels({ canAdjustKey: true }, { ...schedule, packageId: null }),
      ).toEqual([])
    })

    it('calls the handlers with the row, and still opens the exam', () => {
      const onParticipants = vi.fn()
      const onOpen = vi.fn()
      const props = (row: GradingSchedule) =>
        actions(
          {
            canParticipants: true,
            onParticipants,
            onOpen,
          },
          row,
        ).props as {
          items: { label: string; onClick: () => void }[]
          onView: () => void
        }

      props(makeup).items[0].onClick()
      props(schedule).onView()

      expect(onParticipants).toHaveBeenCalledWith(makeup)
      expect(onOpen).toHaveBeenCalledWith(schedule)
    })

    it('marks a makeup in the type column', () => {
      const type = buildGradingScheduleColumns({ onOpen: vi.fn() }).find(
        (column) => column.id === 'type',
      )!.meta as { mobileValue: (row: GradingSchedule) => string }

      expect(type.mobileValue(makeup)).toBe('ASTS · Susulan')
    })
  })

  it('opens the exam of the row', () => {
    const onOpen = vi.fn()
    const cell = buildGradingScheduleColumns({ onOpen }).find(
      (column) => column.id === 'actions',
    )!.cell as Cell<GradingSchedule>

    ;(
      (cell({ row: { original: schedule } }) as VNode).props as {
        onView: () => void
      }
    ).onView()

    expect(onOpen).toHaveBeenCalledWith(schedule)
  })

  it('invites the teacher to grade a session that waits and only to look at the others', () => {
    const cell = buildGradingSessionColumns({ onOpen: vi.fn() }).find(
      (column) => column.id === 'actions',
    )!.cell as Cell<GradingSessionRow>
    const label = (row: GradingSessionRow) =>
      (cell({ row: { original: row } }) as VNode).props!.viewLabel as string

    expect(label(session())).toBe('Nilai')
    expect(label(session({ awaitingGrading: false, status: 'GRADED' }))).toBe(
      'Lihat',
    )
  })

  it('shows the score and whether it reached the assessment', () => {
    const built = buildGradingSessionColumns({ onOpen: vi.fn() })
    const text = (id: string, row: GradingSessionRow) =>
      (
        built.find((column) => column.id === id)!.meta as {
          mobileValue: (value: GradingSessionRow) => string
        }
      ).mobileValue(row)

    expect(text('score', session({ rawScore: 8, maxScore: 10 }))).toBe('8 / 10')
    expect(text('score', session())).toBe('-')
    expect(text('publication', session({ publication: 'SENT' }))).toBe(
      'Terkirim ke penilaian',
    )
    expect(text('status', session())).toBe('Menunggu penilaian')
  })

  it('lists a student who has not sat with a zero score and no grading action', () => {
    const built = buildGradingSessionColumns({ onOpen: vi.fn() })
    const text = (id: string, row: GradingSessionRow) =>
      (
        built.find((column) => column.id === id)!.meta as {
          mobileValue: (value: GradingSessionRow) => string
        }
      ).mobileValue(row)
    const absent = session({
      sessionId: null,
      status: null,
      awaitingGrading: false,
      rawScore: null,
      maxScore: null,
    })
    const action = built.find((column) => column.id === 'actions')!
      .cell as Cell<GradingSessionRow>

    expect(text('score', absent)).toBe('0')
    expect(text('status', absent)).toBe('Belum mengerjakan')
    expect(text('status', { ...absent, makeup: true })).toBe(
      'Belum ikut susulan',
    )
    expect(action({ row: { original: absent } })).toBe('-')
  })

  it('marks the sessions of a makeup in a Susulan column instead of counting exits', () => {
    const built = buildGradingSessionColumns({ onOpen: vi.fn() })
    const text = (row: GradingSessionRow) =>
      (
        built.find((column) => column.id === 'makeup')!.meta as {
          mobileValue: (value: GradingSessionRow) => string
        }
      ).mobileValue(row)

    expect(built.some((column) => column.id === 'exits')).toBe(false)
    expect(text(session())).toBe('-')
    expect(text(session({ makeup: true }))).toBe('Susulan')
  })

  it('shows the participant number and the name in separate columns, without the nis', () => {
    const built = buildGradingSessionColumns({ onOpen: vi.fn() })
    const ids = built.map((column) => column.id)
    const text = (id: string, row: GradingSessionRow) =>
      (
        built.find((column) => column.id === id)!.meta as {
          mobileValue?: (value: GradingSessionRow) => string
        }
      ).mobileValue?.(row)

    expect(ids.slice(0, 2)).toEqual(['participantNumber', 'student'])
    expect(text('participantNumber', session())).toBe('26-0001')
    expect(
      text('participantNumber', session({ participantNumber: null })),
    ).toBe('-')
  })
})
