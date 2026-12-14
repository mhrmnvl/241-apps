import { onUnmounted, ref, type Ref } from 'vue'
import { SYNC_DEBOUNCE_MS, SYNC_INTERVAL_MS } from '../logic/answerSync'
import {
  createServerClock,
  secondsUntilSubmitAllowed,
} from '../logic/examClock'
import { studentExamService } from '../services/studentExamService'

const DEFAULT_HEARTBEAT_INTERVAL_MS = 15_000

export function useExamSessionTimers(options: {
  monotonic?: () => number
  submitted: Ref<boolean>
  onExpired?: () => void
  onTokenReentry?: () => void
  onDeadlineChanged?: (deadline: number, serverTime: string) => void
  onSyncTick: () => Promise<void>
}) {
  const remaining = ref(0)
  const submitGateSeconds = ref(0)
  const timeUp = ref(false)
  const clock = createServerClock(
    options.monotonic ?? (() => performance.now()),
  )

  let deadline = 0
  let startedAt = ''
  let minSubmitMinutes = 0
  let ticker: ReturnType<typeof setInterval> | null = null
  let syncTicker: ReturnType<typeof setInterval> | null = null
  let heartbeatTicker: ReturnType<typeof setInterval> | null = null
  let debounceTimer: ReturnType<typeof setTimeout> | null = null

  function setPaperGate(
    nextStartedAt: string,
    nextMinSubmitMinutes: number,
    serverTime?: string,
  ) {
    startedAt = nextStartedAt
    minSubmitMinutes = nextMinSubmitMinutes
    if (serverTime) clock.sync(serverTime)
    refreshGate()
  }

  function refreshGate() {
    submitGateSeconds.value = secondsUntilSubmitAllowed(
      startedAt,
      minSubmitMinutes,
      deadline,
      clock.now(),
    )
  }

  function stopClock() {
    clearInterval(ticker ?? undefined)
    ticker = null
  }

  function stopAutoSync() {
    clearInterval(syncTicker ?? undefined)
    syncTicker = null
    clearTimeout(debounceTimer ?? undefined)
    debounceTimer = null
  }

  function stopHeartbeat() {
    clearInterval(heartbeatTicker ?? undefined)
    heartbeatTicker = null
  }

  function expire() {
    stopClock()
    stopAutoSync()
    remaining.value = 0
    if (timeUp.value) return
    timeUp.value = true
    options.onExpired?.()
  }

  function startClock(nextDeadline: number, serverTime: number | string) {
    deadline = nextDeadline
    clock.sync(serverTime)
    const tick = () => {
      remaining.value = Math.max(0, deadline - clock.now())
      refreshGate()
      if (remaining.value <= 0) expire()
    }
    tick()
    stopClock()
    ticker = setInterval(tick, 1000)
  }

  function startAutoSync() {
    stopAutoSync()
    if (timeUp.value) return
    syncTicker = setInterval(() => void options.onSyncTick(), SYNC_INTERVAL_MS)
  }

  function scheduleSync() {
    if (timeUp.value) return
    clearTimeout(debounceTimer ?? undefined)
    debounceTimer = setTimeout(() => {
      debounceTimer = null
      void options.onSyncTick()
    }, SYNC_DEBOUNCE_MS)
  }

  async function beat(targetSessionId: string) {
    if (options.submitted.value) return
    try {
      const result = await studentExamService.heartbeat(targetSessionId)
      if (result.requiresTokenReentry) {
        stopHeartbeat()
        options.onTokenReentry?.()
      }
      const next = Date.parse(result.deadline)
      if (!timeUp.value && Number.isFinite(next) && next !== deadline) {
        startClock(next, result.serverTime)
        options.onDeadlineChanged?.(next, result.serverTime)
      }
    } catch {
      return
    }
  }

  function startHeartbeat(
    targetSessionId: string,
    intervalMs = DEFAULT_HEARTBEAT_INTERVAL_MS,
  ) {
    stopHeartbeat()
    heartbeatTicker = setInterval(() => void beat(targetSessionId), intervalMs)
  }

  function stopAll() {
    stopClock()
    stopAutoSync()
    stopHeartbeat()
  }

  onUnmounted(stopAll)

  return {
    remaining,
    submitGateSeconds,
    timeUp,
    setPaperGate,
    startClock,
    stopClock,
    expire,
    startAutoSync,
    scheduleSync,
    startHeartbeat,
    stopHeartbeat,
    stopAll,
  }
}
