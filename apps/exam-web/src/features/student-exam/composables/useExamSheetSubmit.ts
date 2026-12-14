import { computed, nextTick, ref, type Ref } from 'vue'
import type { Router } from 'vue-router'
import { sebQuitUrl } from '@/shared/seb'
import { API_ERROR_CODES, ExamApiError } from '../services/studentExamService'
import type { PaperQuestion, SubmittedSession } from '../types'

const TIME_UP_RETRY_MS = 10_000
const TIME_UP_RETRY_MAX_MS = 60_000

export function useExamSheetSubmit(options: {
  sessionId: string
  router: Router
  questions: Ref<PaperQuestion[]>
  loading: Ref<boolean>
  error: Ref<string | null>
  errorCode: Ref<string | null>
  submitted: Ref<boolean>
  submitGateSeconds: Ref<number>
  submitGateMinutes: Ref<number>
  isLast: Ref<boolean>
  confirmSubmit: Ref<boolean>
  confirmLeave: Ref<boolean>
  showList: Ref<boolean>
  loadSession: (id: string) => Promise<void>
  submitSession: (id: string) => Promise<SubmittedSession>
  onConnectivityChanged: (online: boolean) => void
}) {
  const submitting = ref(false)
  const submitError = ref<string | null>(null)
  const finished = ref(false)
  const notStored = ref(false)
  const gateNotice = ref<string | null>(null)
  const timeUpOpen = ref(false)
  const timeUpError = ref<string | null>(null)
  const offline = ref(false)
  const timeUpAutoRetry = ref(true)

  let timeUpFailures = 0
  let timeUpTimer: ReturnType<typeof setTimeout> | null = null

  function clearTimeUpTimer() {
    clearTimeout(timeUpTimer ?? undefined)
    timeUpTimer = null
  }

  function finish(answersStored: boolean) {
    clearTimeUpTimer()
    notStored.value = !answersStored
    window.sessionStorage.removeItem(`cbt:deadline:${options.sessionId}`)
    timeUpOpen.value = false
    finished.value = true
    const quitUrl = sebQuitUrl()
    if (quitUrl) void nextTick(() => window.location.assign(quitUrl))
  }

  async function sendTimeUp() {
    clearTimeUpTimer()
    if (submitting.value || options.loading.value || finished.value) return
    submitting.value = true
    timeUpError.value = null
    try {
      if (options.questions.value.length === 0) {
        await options.loadSession(options.sessionId)
        if (options.questions.value.length === 0) {
          throw new ExamApiError(
            options.error.value ?? 'Soal gagal dimuat.',
            options.errorCode.value,
          )
        }
      }
      const result = await options.submitSession(options.sessionId)
      timeUpFailures = 0
      finish(result.answersStored)
    } catch (cause) {
      const code = cause instanceof ExamApiError ? cause.code : null
      if (
        code === API_ERROR_CODES.WINDOW_CLOSED ||
        code === API_ERROR_CODES.SESSION_LOST
      ) {
        finish(false)
        return
      }
      offline.value = !navigator.onLine
      timeUpError.value =
        cause instanceof Error ? cause.message : 'Ujian gagal dikumpulkan.'
      timeUpAutoRetry.value =
        code !== API_ERROR_CODES.SESSION_LOCKED_BY_VIOLATION &&
        code !== API_ERROR_CODES.TOKEN_REENTRY_REQUIRED
      if (!timeUpAutoRetry.value) return
      timeUpFailures += 1
      timeUpTimer = setTimeout(
        () => void sendTimeUp(),
        Math.min(
          TIME_UP_RETRY_MS * 2 ** (timeUpFailures - 1),
          TIME_UP_RETRY_MAX_MS,
        ),
      )
    } finally {
      submitting.value = false
    }
  }

  function handleExpired() {
    if (finished.value) return
    options.confirmSubmit.value = false
    options.confirmLeave.value = false
    options.showList.value = false
    timeUpOpen.value = true
    void sendTimeUp()
  }

  async function submitNow() {
    if (submitting.value || options.submitted.value) return
    submitting.value = true
    submitError.value = null
    gateNotice.value = null
    try {
      const result = await options.submitSession(options.sessionId)
      finish(result.answersStored)
    } catch (cause) {
      const code = cause instanceof ExamApiError ? cause.code : null
      if (code === API_ERROR_CODES.MIN_SUBMIT) {
        gateNotice.value =
          cause instanceof Error
            ? cause.message
            : 'Belum waktunya mengumpulkan.'
      } else if (code === API_ERROR_CODES.WINDOW_CLOSED) {
        submitError.value =
          cause instanceof Error
            ? cause.message
            : 'Waktu pengumpulan sudah habis.'
      } else {
        submitError.value =
          cause instanceof Error ? cause.message : 'Ujian gagal dikumpulkan.'
      }
    } finally {
      submitting.value = false
      options.confirmSubmit.value = false
      if (timeUpOpen.value && !finished.value) void sendTimeUp()
    }
  }

  function onOnline() {
    offline.value = false
    options.onConnectivityChanged(true)
    if (timeUpOpen.value && timeUpError.value) void sendTimeUp()
  }

  function onOffline() {
    offline.value = true
    options.onConnectivityChanged(false)
  }

  function leave() {
    if (finished.value) {
      void options.router.replace({ name: 'student-exam-list' })
      return
    }
    options.confirmLeave.value = true
  }

  function leaveConfirmed() {
    options.confirmLeave.value = false
    void options.router.replace({ name: 'student-exam-list' })
  }

  const timeUpStatus = computed(() => {
    if (submitting.value || !timeUpError.value) return 'Jawaban sedang dikirim…'
    if (offline.value) {
      return 'Menunggu koneksi… Jawaban tetap tersimpan di perangkat ini.'
    }
    return timeUpAutoRetry.value
      ? 'Jawaban akan dikirim ulang otomatis.'
      : 'Hubungi pengawas, lalu tekan Kirim ulang.'
  })

  const submitLabel = computed(() =>
    submitting.value
      ? 'Mengirim…'
      : options.submitGateSeconds.value > 0
        ? `Kumpulkan (${options.submitGateMinutes.value} mnt)`
        : 'Selesai & Kumpulkan',
  )

  const nextLabel = computed(() =>
    options.isLast.value
      ? submitting.value
        ? 'Mengirim…'
        : options.submitGateSeconds.value > 0
          ? `Kumpulkan (${options.submitGateMinutes.value} mnt)`
          : 'Kumpulkan'
      : 'Selanjutnya',
  )

  return {
    submitting,
    submitError,
    finished,
    notStored,
    gateNotice,
    timeUpOpen,
    timeUpError,
    timeUpStatus,
    submitLabel,
    nextLabel,
    clearTimeUpTimer,
    handleExpired,
    sendTimeUp,
    submitNow,
    onOnline,
    onOffline,
    leave,
    leaveConfirmed,
  }
}
