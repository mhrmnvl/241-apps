import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { studentEnrollmentApi } from '@/features/lookup/classroom'
import type { StudentEnrollment } from '@/features/lookup/classroom'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examEventApi } from '../api/examEventApi'
import type {
  RoomSeat,
  SeatAssignPayload,
  SeatGenerateBody,
  SeatGenerateResult,
} from '../types'
import type { Outcome } from './examEventTypes'

export type SeatGenerateOutcome =
  | { success: true; data: SeatGenerateResult }
  | { success: false; error: string; code?: string }

export interface SeatedStudent extends RoomSeat {
  name: string | null
  nis: string | null
  nisn: string | null
  classroomName: string | null
  gradeName: string | null
  className: string | null
}

export interface CandidateStudent {
  studentId: string
  classroomId: string
  name: string | null
  nis: string | null
  nisn: string | null
  classroomName: string | null
  gradeName: string | null
  className: string | null
}

const failure = <T>(err: unknown, fallback: string): Outcome<T> => ({
  success: false,
  error: readServiceError(err, fallback),
})

const toCandidate = (row: StudentEnrollment): CandidateStudent => ({
  studentId: row.studentId,
  classroomId: row.classroomId,
  name: row.student?.user?.profile?.name ?? null,
  nis: null,
  nisn: null,
  classroomName: row.classroom?.displayName ?? null,
  gradeName: row.classroom?.grade?.name ?? null,
  className: row.classroom?.name ?? null,
})

export const examSeatService = {
  async loadSeatedIds(roomIds: string[]): Promise<Outcome<string[]>> {
    try {
      const lists = await Promise.all(
        roomIds.map((id) => examEventApi.getSeats(id)),
      )
      return {
        success: true,
        data: lists.flatMap((seats) => seats.map((seat) => seat.studentId)),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat kursi di ruangan lain.')
    }
  },

  async loadCandidates(
    semesterId: string,
    classroomId?: string,
  ): Promise<CandidateStudent[]> {
    try {
      const [enrollments, students] = await Promise.all([
        fetchAllPages((page, limit) =>
          studentEnrollmentApi.getEnrollments({
            semesterId,
            classroomId,
            status: 'ACTIVE',
            page,
            limit,
          }),
        ),
        fetchAllPages((page, limit) =>
          studentEnrollmentApi.getStudents({ semesterId, page, limit }),
        ),
      ])
      const byId = new Map(students.map((row) => [row.id, row] as const))
      return enrollments.map((row) => {
        const student = byId.get(row.studentId)
        return {
          ...toCandidate(row),
          nis: student?.nis ?? null,
          nisn: student?.nisn ?? null,
        }
      })
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat daftar siswa.')
      return []
    }
  },

  async loadSeats(
    roomId: string,
    semesterId: string,
  ): Promise<Outcome<SeatedStudent[]>> {
    try {
      const [seats, candidates] = await Promise.all([
        examEventApi.getSeats(roomId),
        examSeatService.loadCandidates(semesterId),
      ])
      const byStudent = new Map(
        candidates.map((row) => [row.studentId, row] as const),
      )
      return {
        success: true,
        data: seats.map((seat) => ({
          ...seat,
          name: byStudent.get(seat.studentId)?.name ?? null,
          nis: byStudent.get(seat.studentId)?.nis ?? null,
          nisn: byStudent.get(seat.studentId)?.nisn ?? null,
          classroomName: byStudent.get(seat.studentId)?.classroomName ?? null,
          gradeName: byStudent.get(seat.studentId)?.gradeName ?? null,
          className: byStudent.get(seat.studentId)?.className ?? null,
        })),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat kursi siswa.')
    }
  },

  async assignSeats(
    roomId: string,
    students: SeatAssignPayload[],
  ): Promise<Outcome<RoomSeat[]>> {
    try {
      const response = await examEventApi.assignSeats(roomId, students)
      return { success: true, data: response }
    } catch (err: unknown) {
      return failure(err, 'Gagal membagi kursi.')
    }
  },

  async distributeSeats(
    roomId: string,
    students: SeatAssignPayload[],
    roomIds: string[],
    interleaveByClassroom: boolean,
  ): Promise<Outcome<RoomSeat[]>> {
    try {
      const response = await examEventApi.distributeSeats(roomId, {
        students,
        roomIds,
        interleaveByClassroom,
      })
      return { success: true, data: response }
    } catch (err: unknown) {
      return failure(err, 'Gagal membagi kursi otomatis.')
    }
  },

  async generateSeats(
    eventId: string,
    body: SeatGenerateBody,
  ): Promise<SeatGenerateOutcome> {
    try {
      const response = await examEventApi.generateSeats(eventId, body)
      return { success: true, data: response }
    } catch (err: unknown) {
      const code = err instanceof ServiceRequestError ? err.code : undefined
      return {
        success: false,
        error: readServiceError(err, 'Gagal membuat kursi.'),
        code,
      }
    }
  },
}
