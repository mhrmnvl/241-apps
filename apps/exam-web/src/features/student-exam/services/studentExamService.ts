import { readFailure } from '@mts241alikhlash/web-shared/utils/error-reader'
import { errorSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { readSebProof } from '@/shared/seb'
import { studentExamApi } from '../api/studentExamApi'
import type {
  ActiveSebConfig,
  MyExam,
  ResumedSession,
  SaveAnswerItem,
  SaveAnswersBatchResult,
  SavedAnswer,
  SessionHeartbeat,
  SessionPaper,
  StartedSession,
  SubmitRequest,
  SubmittedSession,
} from '../types'
import { deviceId } from './deviceId'

export function examErrorMessage(error: unknown, fallback: string): string {
  const { code, data, status, message } = readFailure(error)
  const { roomName, participantNumber } = data as {
    roomName?: string | null
    participantNumber?: string | null
  }
  const refused = status >= 400 && status < 500 ? message : ''
  return [
    errorSentence(code, data) || refused || fallback,
    roomName ? `Ruangan: ${roomName}.` : '',
    participantNumber ? `Nomor peserta: ${participantNumber}.` : '',
  ]
    .filter(Boolean)
    .join(' ')
}

export class ExamApiError extends Error {
  constructor(
    message: string,
    readonly code: string | null,
    options?: { cause?: unknown },
  ) {
    super(message, options)
    this.name = 'ExamApiError'
  }
}

export const API_ERROR_CODES = {
  MIN_SUBMIT: 'MIN_SUBMIT',
  WINDOW_CLOSED: 'WINDOW_CLOSED',
  TIME_UP: 'TIME_UP',
  SESSION_LOST: 'SESSION_LOST',
  SESSION_LOCKED_BY_VIOLATION: 'SESSION_LOCKED_BY_VIOLATION',
  TOKEN_REENTRY_REQUIRED: 'TOKEN_REENTRY_REQUIRED',
} as const

const codeOf = (error: unknown) => readFailure(error).code || null

export const studentExamService = {
  async listExams(): Promise<MyExam[]> {
    try {
      return await studentExamApi.listExams()
    } catch (error) {
      throw new Error(examErrorMessage(error, 'Daftar ujian gagal dimuat.'), {
        cause: error,
      })
    }
  },

  async startSession(
    scheduleId: string,
    accessCode: string,
  ): Promise<StartedSession> {
    const seb = await readSebProof()
    try {
      return await studentExamApi.startSession(
        scheduleId,
        accessCode.trim(),
        deviceId(),
        seb ?? undefined,
      )
    } catch (error) {
      throw new ExamApiError(
        examErrorMessage(error, 'Ujian gagal dimulai.'),
        codeOf(error),
        { cause: error },
      )
    }
  },

  async resume(sessionId: string, accessCode: string): Promise<ResumedSession> {
    const seb = await readSebProof()
    try {
      return await studentExamApi.resume(
        sessionId,
        deviceId(),
        accessCode.trim(),
        seb ?? undefined,
      )
    } catch (error) {
      throw new ExamApiError(
        examErrorMessage(error, 'Sesi ujian gagal dilanjutkan.'),
        codeOf(error),
        { cause: error },
      )
    }
  },

  async heartbeat(sessionId: string): Promise<SessionHeartbeat> {
    try {
      return await studentExamApi.heartbeat(sessionId, deviceId())
    } catch (error) {
      throw new Error(examErrorMessage(error, 'Sesi gagal diperbarui.'), {
        cause: error,
      })
    }
  },

  async activeSebConfigs(): Promise<ActiveSebConfig[]> {
    try {
      return await studentExamApi.activeSebConfigs()
    } catch (error) {
      throw new Error(
        examErrorMessage(error, 'Konfigurasi Safe Exam Browser gagal dimuat.'),
        { cause: error },
      )
    }
  },

  async getQuestions(sessionId: string): Promise<SessionPaper> {
    try {
      return await studentExamApi.getQuestions(sessionId, deviceId())
    } catch (error) {
      throw new ExamApiError(
        examErrorMessage(error, 'Soal gagal dimuat.'),
        codeOf(error),
        { cause: error },
      )
    }
  },

  async getAnswers(sessionId: string): Promise<SavedAnswer[]> {
    try {
      return await studentExamApi.getAnswers(sessionId, deviceId())
    } catch (error) {
      throw new ExamApiError(
        examErrorMessage(error, 'Jawaban gagal dimuat.'),
        codeOf(error),
        { cause: error },
      )
    }
  },

  async saveAnswersBatch(
    sessionId: string,
    answers: SaveAnswerItem[],
    pendingLocalCount?: number,
  ): Promise<SaveAnswersBatchResult> {
    try {
      return await studentExamApi.saveAnswersBatch(sessionId, deviceId(), {
        answers,
        pendingLocalCount,
      })
    } catch (error) {
      throw new ExamApiError(
        examErrorMessage(error, 'Jawaban gagal disimpan.'),
        codeOf(error),
        { cause: error },
      )
    }
  },

  async submit(
    sessionId: string,
    payload: SubmitRequest = {},
  ): Promise<SubmittedSession> {
    try {
      return await studentExamApi.submit(sessionId, deviceId(), payload)
    } catch (error) {
      throw new ExamApiError(
        examErrorMessage(error, 'Ujian gagal dikumpulkan.'),
        codeOf(error),
        { cause: error },
      )
    }
  },
}
