import { beforeEach, describe, expect, it, vi } from 'vitest'
import { assessmentClient } from '@/shared/api/clients'
import { finalScoreApi } from './finalScoreApi'

describe('finalScoreApi', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('saves manual scores accepting HTTP 204 No Content', async () => {
    const putSpy = vi.spyOn(assessmentClient, 'PUT').mockResolvedValue({
      data: undefined,
      response: new Response(null, { status: 204 }),
    } as Awaited<ReturnType<typeof assessmentClient.PUT>>)

    await expect(
      finalScoreApi.saveManual(
        'cls-1',
        'sub-1',
        [{ enrollmentId: 'enr-1', score: 92 }],
        'sem-1',
      ),
    ).resolves.toBeUndefined()

    expect(putSpy).toHaveBeenCalledWith(
      '/final-scores/classrooms/{classroomId}/subjects/{subjectId}/manual',
      {
        params: {
          path: { classroomId: 'cls-1', subjectId: 'sub-1' },
          query: { semesterId: 'sem-1' },
        },
        body: { scores: [{ enrollmentId: 'enr-1', score: 92 }] },
      },
    )
  })

  it('fetches subject print DTO from /final-scores/classrooms/{classroomId}/subjects/{subjectId}', async () => {
    const printDto = {
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      className: '7A',
      academicYearName: '2026/2027',
      semesterName: 'Ganjil',
      school: {
        name: 'MTs Persis 241',
        addressLines: ['Garut'],
      },
      subject: {
        subjectId: 'sub-1',
        name: 'Matematika',
        passingScore: 75,
        canEditManual: true,
        submissionStatus: 'NOT_SUBMITTED',
        students: [],
      },
    }
    const getSpy = vi.spyOn(assessmentClient, 'GET').mockResolvedValue({
      data: { statusCode: 200, message: 'ok', data: printDto },
      response: new Response(null, { status: 200 }),
    } as Awaited<ReturnType<typeof assessmentClient.GET>>)

    const result = await finalScoreApi.getSubject('cls-1', 'sub-1', 'sem-1')
    expect(result).toEqual(printDto)
    expect(getSpy).toHaveBeenCalledWith(
      '/final-scores/classrooms/{classroomId}/subjects/{subjectId}',
      {
        params: {
          path: { classroomId: 'cls-1', subjectId: 'sub-1' },
          query: { semesterId: 'sem-1' },
        },
      },
    )
  })
})
