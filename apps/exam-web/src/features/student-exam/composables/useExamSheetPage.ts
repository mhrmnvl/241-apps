import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  readStoredSession,
  updateStoredDeadline,
} from '../logic/answerSyncStorage'
import { isAnswered } from '../logic/exam'
import type { AnswerPayload, Choice, PaperQuestion } from '../types'
import { useExamSession } from './useExamSession'
import { useExamSheetSubmit } from './useExamSheetSubmit'
import { useWideScreen } from './useWideScreen'

export function useExamSheetPage() {
  const route = useRoute()
  const router = useRouter()
  const sessionId = String(route.params.sessionId ?? '')
  const wide = useWideScreen()

  const index = ref(0)
  const showList = ref(false)
  const confirmSubmit = ref(false)
  const confirmLeave = ref(false)
  const doubtful = ref(new Set<string>())
  const examTitle = ref<string | null>(null)
  let scheduleId: string | null = null
  let onExpiredCallback: () => void = () => undefined

  const session = useExamSession({
    onExpired: () => onExpiredCallback(),
    onDeadlineChanged: (deadline, serverTime) =>
      updateStoredDeadline(sessionId, deadline, serverTime),
    onTokenReentry: () => {
      if (!scheduleId) return
      void router.replace({
        name: 'student-exam-token',
        params: { scheduleId },
        query: { resume: sessionId },
      })
    },
  })

  const {
    questions,
    answers,
    loading,
    error,
    errorCode,
    submitted,
    remainingLabel,
    answeredCount,
    sync,
    syncSummaryLabel,
    submitGateMinutes,
    submitGateSeconds,
    canSubmit,
    answersLocked,
  } = session

  const current = computed<PaperQuestion | null>(
    () => questions.value[index.value] ?? null,
  )
  const isLast = computed(() => index.value >= questions.value.length - 1)
  const unanswered = computed(
    () => questions.value.length - answeredCount.value,
  )
  const submitStats = computed(() => [
    { label: 'Dijawab', value: answeredCount.value, tone: 'text-success' },
    { label: 'Ragu-ragu', value: doubtful.value.size, tone: 'text-warning' },
    {
      label: 'Belum dijawab',
      value: unanswered.value,
      tone: 'text-destructive',
    },
    {
      label: 'Belum terkirim',
      value: sync.value.pendingCount,
      tone: sync.value.pendingCount > 0 ? 'text-warning' : 'text-success',
    },
  ])

  const submitState = useExamSheetSubmit({
    sessionId,
    router,
    questions,
    loading,
    error,
    errorCode,
    submitted,
    submitGateSeconds,
    submitGateMinutes,
    isLast,
    confirmSubmit,
    confirmLeave,
    showList,
    loadSession: session.load,
    submitSession: session.submit,
    onConnectivityChanged: session.onConnectivityChanged,
  })
  onExpiredCallback = submitState.handleExpired

  const controlsLocked = computed(
    () => submitState.submitting.value || answersLocked.value,
  )

  function choose(question: PaperQuestion, payload: AnswerPayload) {
    session.answer(question, payload)
  }

  function toggleMulti(question: PaperQuestion, key: Choice['key']) {
    const answer = answers.value.get(question.id)
    const keys = answer && 'keys' in answer ? [...answer.keys] : []
    const position = keys.indexOf(key)
    if (position >= 0) keys.splice(position, 1)
    else keys.push(key)
    keys.sort()
    choose(question, { keys })
  }

  function toggleDoubtful(question: PaperQuestion) {
    const next = new Set(doubtful.value)
    if (next.has(question.id)) next.delete(question.id)
    else next.add(question.id)
    doubtful.value = next
  }

  function go(position: number) {
    if (position < 0 || position >= questions.value.length) return
    index.value = position
    showList.value = false
  }

  function goNext() {
    if (isLast.value) {
      confirmSubmit.value = true
      return
    }
    go(index.value + 1)
  }

  function statusOf(question: PaperQuestion | null): string {
    if (!question) return ''
    if (doubtful.value.has(question.id)) return 'Ragu-ragu'
    return isAnswered(question, answers.value.get(question.id))
      ? 'Sudah dijawab'
      : 'Belum dijawab'
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || showList.value) return
    if (
      confirmSubmit.value ||
      confirmLeave.value ||
      submitState.timeUpOpen.value
    ) {
      return
    }
    const target = event.target as HTMLElement | null
    if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) {
      return
    }
    if (event.key === 'ArrowRight') {
      event.preventDefault()
      go(index.value + 1)
    } else if (event.key === 'ArrowLeft') {
      event.preventDefault()
      go(index.value - 1)
    }
  }

  onMounted(async () => {
    window.addEventListener('keydown', onKeydown)
    window.addEventListener('online', submitState.onOnline)
    window.addEventListener('offline', submitState.onOffline)
    const stored = readStoredSession(sessionId)
    if (stored) {
      session.startClock(stored.deadline, stored.serverTime)
      examTitle.value = stored.examTitle ?? null
      scheduleId = stored.scheduleId ?? null
      session.startHeartbeat(sessionId, stored.heartbeatIntervalMs ?? undefined)
    }
    await session.load(sessionId)
    if (submitState.timeUpOpen.value) void submitState.sendTimeUp()
  })

  onUnmounted(() => {
    window.removeEventListener('keydown', onKeydown)
    window.removeEventListener('online', submitState.onOnline)
    window.removeEventListener('offline', submitState.onOffline)
    submitState.clearTimeUpTimer()
  })

  return {
    sessionId,
    wide,
    index,
    showList,
    confirmSubmit,
    confirmLeave,
    doubtful,
    examTitle,
    questions,
    answers,
    loading,
    error,
    remainingLabel,
    sync,
    syncSummaryLabel,
    canSubmit,
    controlsLocked,
    current,
    isLast,
    unanswered,
    submitStats,
    ...submitState,
    choose,
    toggleMulti,
    toggleDoubtful,
    go,
    goNext,
    statusOf,
  }
}
