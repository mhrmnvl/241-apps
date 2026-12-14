import { beforeEach, describe, expect, it, vi } from 'vitest'
import { assessmentClient } from '@/shared/api/clients'
import { examScoreApi } from './examScoreApi'

const mockedGet = vi.spyOn(assessmentClient, 'GET')
const mockedPut = vi.spyOn(assessmentClient, 'PUT')

describe('examScoreApi', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('reads PaginatedResponse_ExamScoreDto via meta.total across multiple pages', async () => {
    mockedGet
      .mockResolvedValueOnce({
        data: {
          statusCode: 200,
          message: 'ok',
          data: [
            {
              id: 'es-1',
              examSessionId: 'sess-1',
              enrollmentId: 'enr-1',
              studentId: 'stu-1',
              studentName: 'Ahmad',
              studentNis: '241001',
              studentGender: 'MALE',
              subjectId: 'sub-1',
              gradeId: 'grd-1',
              classroomId: 'cls-1',
              classroomName: '7A',
              semesterId: 'sem-1',
              examTitle: 'ASAS',
              eventId: 'ev-1',
              eventName: 'ASAS Ganjil',
              examType: 'FINAL',
              rawScore: 80,
              maxScore: 100,
              score: 80,
              gradedAt: '2026-01-01T00:00:00Z',
            },
          ],
          meta: { page: 1, limit: 100, total: 101 },
        },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: {
          statusCode: 200,
          message: 'ok',
          data: [
            {
              id: 'es-2',
              examSessionId: 'sess-2',
              enrollmentId: 'enr-2',
              studentId: 'stu-2',
              studentName: 'Budi',
              studentNis: '241002',
              studentGender: 'MALE',
              subjectId: 'sub-1',
              gradeId: 'grd-1',
              classroomId: 'cls-1',
              classroomName: '7A',
              semesterId: 'sem-1',
              examTitle: 'ASAS',
              eventId: 'ev-1',
              eventName: 'ASAS Ganjil',
              examType: 'FINAL',
              rawScore: 90,
              maxScore: 100,
              score: 90,
              gradedAt: '2026-01-01T00:00:00Z',
            },
          ],
          meta: { page: 2, limit: 100, total: 101 },
        },
        response: new Response(null, { status: 200 }),
      })

    const rows = await examScoreApi.listAllScores({ semesterId: 'sem-1' })

    expect(rows).toHaveLength(2)
    expect(mockedGet).toHaveBeenCalledTimes(2)
    expect(mockedGet).toHaveBeenNthCalledWith(1, '/exam-scores', {
      params: { query: { semesterId: 'sem-1', page: 1, limit: 100 } },
    })
    expect(mockedGet).toHaveBeenNthCalledWith(2, '/exam-scores', {
      params: { query: { semesterId: 'sem-1', page: 2, limit: 100 } },
    })
  })

  it('saves adjustments handling 204 No Content response cleanly', async () => {
    mockedPut.mockResolvedValue({
      data: undefined,
      response: new Response(null, { status: 204 }),
    })

    await expect(
      examScoreApi.saveAdjustments(
        {
          classroomId: 'cls-1',
          subjectId: 'sub-1',
          semesterId: 'sem-1',
          examTitle: 'ASAS',
          eventName: 'ASAS Ganjil',
          examType: 'FINAL',
        },
        [{ studentId: 'stu-1', adjustedScore: 85 }],
      ),
    ).resolves.toBeUndefined()

    expect(mockedPut).toHaveBeenCalledWith('/exam-scores/adjustments', {
      body: {
        classroomId: 'cls-1',
        subjectId: 'sub-1',
        semesterId: 'sem-1',
        examTitle: 'ASAS',
        eventName: 'ASAS Ganjil',
        examType: 'FINAL',
        scores: [{ studentId: 'stu-1', adjustedScore: 85 }],
      },
    })
  })
})
