import { describe, expect, it, vi } from 'vitest'
import { useQuestionTimer } from '../useQuestionTimer'

describe('useQuestionTimer', () => {
  it('counts down, triggers tick during last 5 seconds, triggers timeout at 0, and supports pause/resume/reset', () => {
    vi.useFakeTimers()
    const onTick = vi.fn()
    const onTimeout = vi.fn()
    const timer = useQuestionTimer({ onTick, onTimeout })
    timer.start(6)
    vi.advanceTimersByTime(1000)
    expect(timer.secondsLeft.value).toBe(5)
    expect(onTick).toHaveBeenCalledTimes(1)

    timer.pause()
    vi.advanceTimersByTime(3000)
    expect(timer.secondsLeft.value).toBe(5)

    timer.resume()
    vi.advanceTimersByTime(5000)
    expect(timer.secondsLeft.value).toBe(0)
    expect(timer.expired.value).toBe(true)
    expect(onTimeout).toHaveBeenCalledTimes(1)

    timer.reset()
    expect(timer.secondsLeft.value).toBe(6)
    expect(timer.expired.value).toBe(false)
    timer.stop()
    vi.useRealTimers()
  })
})
