import { onUnmounted, ref } from 'vue'
import { isGameMotionEnabled } from '@/shared/motion/useMotionPreference'
import type { WheelSegment } from '../domain/types'

export interface WheelAnimatorOptions {
  onTick?: () => void
  spinDurationMs?: number
}

export function useWheelAnimator(options: WheelAnimatorOptions = {}) {
  const spinning = ref(false)
  const rotationDeg = ref(0)
  const pointerFlick = ref(false)
  const landedSegment = ref<WheelSegment | null>(null)
  let rafId: number | null = null
  let openTimeout: number | null = null
  let flickTimeout: number | null = null

  function clearTimers(): void {
    if (rafId !== null && typeof cancelAnimationFrame === 'function') {
      cancelAnimationFrame(rafId)
    }
    rafId = null
    if (openTimeout !== null) window.clearTimeout(openTimeout)
    openTimeout = null
    if (flickTimeout !== null) window.clearTimeout(flickTimeout)
    flickTimeout = null
    pointerFlick.value = false
  }

  onUnmounted(clearTimers)

  function spin(
    segments: readonly WheelSegment[],
    onLand: (segment: WheelSegment) => void,
    forcedIndex?: number,
  ): void {
    if (spinning.value || segments.length === 0) return
    clearTimers()
    spinning.value = true
    landedSegment.value = null

    const targetIndex =
      forcedIndex !== undefined
        ? ((forcedIndex % segments.length) + segments.length) % segments.length
        : Math.floor(Math.random() * segments.length)
    const target = segments[targetIndex]
    if (!target) {
      spinning.value = false
      return
    }

    const sliceDeg = 360 / segments.length
    const centerDeg = targetIndex * sliceDeg + sliceDeg / 2
    const targetMod = (360 - centerDeg) % 360
    const currentMod = ((rotationDeg.value % 360) + 360) % 360
    const delta = (targetMod - currentMod + 360) % 360
    const startDeg = rotationDeg.value
    const totalDelta = 5 * 360 + delta
    const duration = !isGameMotionEnabled()
      ? 0
      : (options.spinDurationMs ?? 3200)

    if (duration <= 0 || typeof requestAnimationFrame !== 'function') {
      rotationDeg.value = startDeg + totalDelta
      spinning.value = false
      landedSegment.value = target
      onLand(target)
      return
    }

    const startTime = performance.now()
    let lastSlice = Math.floor(startDeg / sliceDeg)

    const step = (now: number) => {
      const t = Math.min(1, (now - startTime) / duration)
      const eased = 1 - Math.pow(1 - t, 3)
      const current = startDeg + totalDelta * eased
      rotationDeg.value = current
      const slice = Math.floor(current / sliceDeg)
      if (slice !== lastSlice) {
        lastSlice = slice
        pointerFlick.value = true
        if (flickTimeout !== null) window.clearTimeout(flickTimeout)
        flickTimeout = window.setTimeout(() => {
          pointerFlick.value = false
          flickTimeout = null
        }, 80)
        options.onTick?.()
      }
      if (t < 1) {
        rafId = requestAnimationFrame(step)
        return
      }
      rafId = null
      spinning.value = false
      landedSegment.value = target
      openTimeout = window.setTimeout(() => {
        openTimeout = null
        onLand(target)
      }, 650)
    }

    rafId = requestAnimationFrame(step)
  }

  return {
    spinning,
    rotationDeg,
    pointerFlick,
    landedSegment,
    spin,
    resetTimers: clearTimers,
  }
}
