import { computed, ref, shallowRef } from 'vue'
import {
  answeredCount as countAnsweredRows,
  clearRows,
  loadRows,
  pendingRows,
  prepareSubmit,
  recordAnswer,
  saveRows,
  syncLabel,
  syncPendingAnswers,
  syncSummary,
  type AnswerRow,
} from '../logic/answerSync'
import {
  confirmSubmittedRows,
  restoreSessionAnswers,
} from '../logic/answerSyncStorage'
import { formatRemaining, isAnswered } from '../logic/exam'
import {
  API_ERROR_CODES,
  ExamApiError,
  studentExamService,
} from '../services/studentExamService'
import type { AnswerPayload, PaperQuestion } from '../types'
import { useExamSessionTimers } from './useExamSessionTimers'

export interface UseExamSessionOptions {
  onExpired?: () => void
  isOnline?: () => boolean
  newClientId?: () => string
  storage?: () => Storage
  monotonic?: () => number
  onTokenReentry?: () => void
  onDeadlineChanged?: (deadline: number, serverTime: string) => void
}

export function useExamSession(options: UseExamSessionOptions = {}) {
  const questions = ref<PaperQuestion[]>([])
  const answers = ref(new Map<string, AnswerPayload>())
  const rows = shallowRef(new Map<string, AnswerRow>())
  const loading = ref(true)
  const error = ref<string | null>(null)
  const errorCode = ref<string | null>(null)
  const submitted = ref(false)
  const submitting = ref(false)

  const newClientId = options.newClientId ?? (() => crypto.randomUUID())
  const isOnline = options.isOnline ?? (() => navigator.onLine)
  const storage = options.storage ?? (() => window.localStorage)

  let sessionId = ''
  let syncing = false

  function publish(next: Map<string, AnswerRow>) {
    rows.value = new Map(next)
    if (sessionId) saveRows(storage(), sessionId, rows.value)
  }

  async function syncNow() {
    if (syncing || submitted.value || timers.timeUp.value || !sessionId) return
    if (pendingRows(rows.value).length === 0) return
    if (!isOnline()) return
    syncing = true
    try {
      await syncPendingAnswers(
        rows.value,
        sessionId,
        studentExamService,
        Date.now,
        newClientId,
      )
      error.value = null
    } catch (cause) {
      if (
        cause instanceof ExamApiError &&
        cause.code === API_ERROR_CODES.TIME_UP
      ) {
        timers.expire()
        return
      }
      error.value =
        cause instanceof Error ? cause.message : 'Jawaban gagal disimpan.'
    } finally {
      syncing = false
      publish(rows.value)
    }
  }

  const timers = useExamSessionTimers({
    monotonic: options.monotonic,
    submitted,
    onExpired: options.onExpired,
    onTokenReentry: options.onTokenReentry,
    onDeadlineChanged: options.onDeadlineChanged,
    onSyncTick: syncNow,
  })

  const answeredCount = computed(() => countAnsweredRows(rows.value))
  const remainingLabel = computed(() => formatRemaining(timers.remaining.value))
  const expired = computed(() => timers.timeUp.value)
  const sync = computed(() => syncSummary(rows.value))
  const syncSummaryLabel = computed(() => syncLabel(sync.value))
  const submitGateMinutes = computed(() =>
    Math.ceil(timers.submitGateSeconds.value / 60),
  )
  const canSubmit = computed(
    () =>
      !submitting.value &&
      !submitted.value &&
      timers.submitGateSeconds.value === 0,
  )
  const answersLocked = computed(
    () => submitting.value || submitted.value || timers.timeUp.value,
  )

  async function load(nextSessionId: string) {
    sessionId = nextSessionId
    loading.value = true
    error.value = null
    errorCode.value = null
    try {
      const [paper, saved] = await Promise.all([
        studentExamService.getQuestions(nextSessionId),
        studentExamService.getAnswers(nextSessionId),
      ])
      questions.value = paper.questions
      timers.setPaperGate(
        paper.startedAt,
        paper.minSubmitMinutes,
        paper.serverTime,
      )
      const restored = restoreSessionAnswers(
        saved,
        loadRows(storage(), nextSessionId),
        newClientId,
        Date.now(),
      )
      answers.value = restored.answers
      publish(restored.rows)
      timers.startAutoSync()
    } catch (cause) {
      errorCode.value = cause instanceof ExamApiError ? cause.code : null
      error.value =
        cause instanceof Error ? cause.message : 'Soal gagal dimuat.'
    } finally {
      loading.value = false
    }
  }

  function onConnectivityChanged(online: boolean) {
    if (!online || submitted.value) return
    timers.scheduleSync()
  }

  function answer(question: PaperQuestion, payload: AnswerPayload): boolean {
    if (answersLocked.value) return false
    answers.value = new Map(answers.value).set(question.id, payload)
    recordAnswer(rows.value, question.id, payload, Date.now(), newClientId)
    publish(rows.value)
    timers.scheduleSync()
    return true
  }

  async function submit(targetSessionId: string) {
    if (submitting.value) throw new Error('Pengumpulan sedang berjalan.')
    submitting.value = true
    try {
      const request = await prepareSubmit(
        rows.value,
        targetSessionId,
        studentExamService,
        Date.now,
        newClientId,
      )
      const pending = pendingRows(rows.value)
      publish(rows.value)
      const result = await studentExamService.submit(targetSessionId, request)
      if (result.answersStored) {
        confirmSubmittedRows(rows.value, pending, Date.now())
      }
      publish(rows.value)
      if (pendingRows(rows.value).length === 0) {
        clearRows(storage(), targetSessionId)
      }
      submitted.value = true
      timers.stopAll()
      return result
    } finally {
      submitting.value = false
    }
  }

  return {
    questions,
    answers,
    loading,
    error,
    errorCode,
    submitted,
    submitting,
    remaining: timers.remaining,
    remainingLabel,
    answeredCount,
    expired,
    submitGateSeconds: timers.submitGateSeconds,
    submitGateMinutes,
    canSubmit,
    answersLocked,
    sync,
    syncSummaryLabel,
    startClock: timers.startClock,
    stopClock: timers.stopClock,
    load,
    answer,
    submit,
    syncNow,
    startHeartbeat: timers.startHeartbeat,
    stopHeartbeat: timers.stopHeartbeat,
    onConnectivityChanged,
    isAnswered,
  }
}
