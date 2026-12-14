import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { examClient } from '@/shared/api/clients'
import type { SebProof } from '@/shared/seb'
import type { SaveAnswersBatchRequest, SubmitRequest } from '../types'

const platformHeaders = { 'X-Client-Platform': 'web' } as const

const deviceHeader = (deviceId: string) => ({
  'X-Device-Id': deviceId,
})

export const studentExamApi = {
  listExams: () => unwrap(examClient.GET('/me/exams')),

  startSession: (
    scheduleId: string,
    accessCode: string,
    deviceId: string,
    seb?: SebProof,
  ) =>
    unwrap(
      examClient.POST('/me/exams/{scheduleId}/sessions', {
        params: { path: { scheduleId } },
        body: { accessCode, deviceId, seb },
        headers: platformHeaders,
      }),
    ),

  activeSebConfigs: () => unwrap(examClient.GET('/seb-configs/active')),

  resume: (
    sessionId: string,
    deviceId: string,
    accessCode: string,
    seb?: SebProof,
  ) =>
    unwrap(
      examClient.POST('/student-exams/{sessionId}/resume', {
        params: { path: { sessionId } },
        headers: platformHeaders,
        body: { accessCode, deviceId, seb },
      }),
    ),

  heartbeat: (sessionId: string, deviceId: string) =>
    unwrap(
      examClient.POST('/student-exams/{sessionId}/heartbeat', {
        params: { path: { sessionId }, header: deviceHeader(deviceId) },
        headers: platformHeaders,
      }),
    ),

  getQuestions: (sessionId: string, deviceId: string) =>
    unwrap(
      examClient.GET('/student-exams/{sessionId}/questions', {
        params: { path: { sessionId }, header: deviceHeader(deviceId) },
        headers: platformHeaders,
      }),
    ),

  getAnswers: (sessionId: string, deviceId: string) =>
    unwrap(
      examClient.GET('/student-exams/{sessionId}/answers', {
        params: { path: { sessionId }, header: deviceHeader(deviceId) },
        headers: platformHeaders,
      }),
    ),

  saveAnswersBatch: (
    sessionId: string,
    deviceId: string,
    body: SaveAnswersBatchRequest,
  ) =>
    unwrap(
      examClient.POST('/student-exams/{sessionId}/answers/batch', {
        params: { path: { sessionId }, header: deviceHeader(deviceId) },
        headers: platformHeaders,
        body,
      }),
    ),

  submit: (sessionId: string, deviceId: string, body: SubmitRequest = {}) =>
    unwrap(
      examClient.POST('/student-exams/{sessionId}/submit', {
        params: { path: { sessionId }, header: deviceHeader(deviceId) },
        headers: platformHeaders,
        body,
      }),
    ),
}
