import { getCurrentScope, onScopeDispose, ref } from 'vue'

export interface UseQuestionTimerOptions {
  onTick?: () => void
  onTimeout?: () => void
}

export function useQuestionTimer(options: UseQuestionTimerOptions = {}) {
  const initialSeconds = ref(0)
  const secondsLeft = ref(0)
  const running = ref(false)
  const expired = ref(false)
  let intervalId: ReturnType<typeof setInterval> | null = null

  function clearTicker(): void {
    if (intervalId !== null) {
      clearInterval(intervalId)
      intervalId = null
    }
  }

  function startInterval(): void {
    clearTicker()
    intervalId = setInterval(() => {
      if (secondsLeft.value <= 1) {
        secondsLeft.value = 0
        running.value = false
        expired.value = true
        clearTicker()
        options.onTimeout?.()
        return
      }
      secondsLeft.value -= 1
      if (secondsLeft.value <= 5) {
        options.onTick?.()
      }
    }, 1000)
  }

  function start(totalSeconds: number): void {
    clearTicker()
    initialSeconds.value = totalSeconds
    secondsLeft.value = totalSeconds
    expired.value = false
    if (totalSeconds <= 0) {
      running.value = false
      return
    }
    running.value = true
    startInterval()
  }

  function pause(): void {
    if (!running.value) return
    running.value = false
    clearTicker()
  }

  function resume(): void {
    if (running.value || expired.value || secondsLeft.value <= 0) return
    running.value = true
    startInterval()
  }

  function reset(): void {
    start(initialSeconds.value)
  }

  function stop(): void {
    clearTicker()
    running.value = false
    expired.value = false
    secondsLeft.value = 0
    initialSeconds.value = 0
  }

  if (getCurrentScope()) {
    onScopeDispose(() => {
      clearTicker()
    })
  }

  return {
    secondsLeft,
    running,
    expired,
    start,
    pause,
    resume,
    reset,
    stop,
  }
}
