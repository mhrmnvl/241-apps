import { beforeEach, describe, expect, it, vi } from 'vitest'

const { GET, POST } = vi.hoisted(() => ({
  GET: vi.fn(),
  POST: vi.fn(),
}))

vi.mock('@/shared/api/clients', () => ({
  examClient: { GET, POST },
}))

import { studentExamApi } from './studentExamApi'

const ok = (data: unknown) => ({
  data: { data },
  response: new Response(null, { status: 200 }),
})

const deviceHeader = { 'X-Device-Id': 'dev' }
const platformHeaders = { 'X-Client-Platform': 'web' }

beforeEach(() => {
  vi.clearAllMocks()
})

describe('studentExamApi', () => {
  it('lists my exams', async () => {
    GET.mockResolvedValue(ok([{ id: 'e' }]))
    await expect(studentExamApi.listExams()).resolves.toEqual([{ id: 'e' }])
    expect(GET).toHaveBeenCalledWith('/me/exams')
  })

  it('starts a session with the access code and platform header', async () => {
    POST.mockResolvedValue(ok({ sessionId: 's' }))
    await expect(
      studentExamApi.startSession('a/b', 'CODE', 'dev'),
    ).resolves.toEqual({ sessionId: 's' })
    expect(POST).toHaveBeenCalledWith('/me/exams/{scheduleId}/sessions', {
      params: { path: { scheduleId: 'a/b' } },
      body: { accessCode: 'CODE', deviceId: 'dev' },
      headers: platformHeaders,
    })
  })

  it('gets the questions with X-Device-Id in params.header and X-Client-Platform in headers', async () => {
    GET.mockResolvedValue(ok({ questions: [] }))
    await expect(studentExamApi.getQuestions('s', 'dev')).resolves.toEqual({
      questions: [],
    })
    expect(GET).toHaveBeenCalledWith('/student-exams/{sessionId}/questions', {
      params: { path: { sessionId: 's' }, header: deviceHeader },
      headers: platformHeaders,
    })
  })

  it('gets the saved answers with separated device and platform headers', async () => {
    GET.mockResolvedValue(ok([]))
    await expect(studentExamApi.getAnswers('s', 'dev')).resolves.toEqual([])
    expect(GET).toHaveBeenCalledWith('/student-exams/{sessionId}/answers', {
      params: { path: { sessionId: 's' }, header: deviceHeader },
      headers: platformHeaders,
    })
  })

  it('saves an answers batch with separated device and platform headers', async () => {
    POST.mockResolvedValue(ok({ confirmedCount: 1 }))
    const body = { answers: [], pendingLocalCount: 0 }
    await expect(
      studentExamApi.saveAnswersBatch('s', 'dev', body),
    ).resolves.toEqual({ confirmedCount: 1 })
    expect(POST).toHaveBeenCalledWith(
      '/student-exams/{sessionId}/answers/batch',
      {
        params: { path: { sessionId: 's' }, header: deviceHeader },
        headers: platformHeaders,
        body,
      },
    )
  })

  it('submits with an empty body by default and separated headers', async () => {
    POST.mockResolvedValue(ok({ status: 'SUBMITTED' }))
    await expect(studentExamApi.submit('s', 'dev')).resolves.toEqual({
      status: 'SUBMITTED',
    })
    expect(POST).toHaveBeenCalledWith('/student-exams/{sessionId}/submit', {
      params: { path: { sessionId: 's' }, header: deviceHeader },
      headers: platformHeaders,
      body: {},
    })
  })

  it('beats the heartbeat with separated device and platform headers', async () => {
    POST.mockResolvedValue(ok({ requiresTokenReentry: false }))
    await expect(studentExamApi.heartbeat('s', 'dev')).resolves.toEqual({
      requiresTokenReentry: false,
    })
    expect(POST).toHaveBeenCalledWith('/student-exams/{sessionId}/heartbeat', {
      params: { path: { sessionId: 's' }, header: deviceHeader },
      headers: platformHeaders,
    })
  })

  it('resumes with deviceId in body, no params.header, and platform header', async () => {
    const seb = { configKeyHash: 'k', pageUrl: 'https://exam.example/p' }
    POST.mockResolvedValue(ok({ requiresTokenReentry: false }))
    await studentExamApi.resume('s', 'dev', 'ABC123', seb)
    expect(POST).toHaveBeenCalledWith('/student-exams/{sessionId}/resume', {
      params: { path: { sessionId: 's' } },
      headers: platformHeaders,
      body: { accessCode: 'ABC123', deviceId: 'dev', seb },
    })
  })
})
