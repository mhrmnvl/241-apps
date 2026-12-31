import { computed, onBeforeUnmount, onMounted, ref, watch, type Ref } from 'vue'
import {
  clampBodyToBounds,
  createInitialBodies,
  stepGravityBodies,
  type GravityBody,
  type StageBounds,
} from '../utils/gravityPhysics'
import { createGravityDragHandlers } from './useGravityDrag'

function detectReducedMotion(): boolean {
  if (
    typeof window === 'undefined' ||
    typeof window.matchMedia !== 'function'
  ) {
    return false
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

function estimateWidth(label: string, maxWidth = 260): number {
  const clampedMax = Math.max(120, maxWidth)
  return Math.min(clampedMax, Math.max(120, label.length * 9 + 36))
}

export function useGravityStage(
  pills: Ref<string[]>,
  stageRef: Ref<HTMLElement | null>,
) {
  const reducedMotion = ref(detectReducedMotion())
  const bodies = ref<GravityBody[]>([])
  const stageBounds = ref<StageBounds>({ width: 760, height: 280 })
  const hasDropped = ref(false)

  const isMoving = ref(false)

  let rafId: number | null = null
  let lastTimestamp = 0
  let observer: IntersectionObserver | null = null

  const normalizedPills = computed(() =>
    pills.value
      .map((label, index) => ({
        id: `pill-${index}-${label.slice(0, 16)}`,
        label,
      }))
      .filter((item) => item.label.trim().length > 0),
  )

  function measureStage(): StageBounds {
    const el = stageRef.value
    const width = el && el.clientWidth > 120 ? el.clientWidth : 760
    const pad = 8
    const pillHeight = 44
    const gap = 8
    const usableWidth = Math.max(120, width - pad * 2)
    const maxPillWidth = Math.min(260, usableWidth)

    let rows = 1
    let rowWidth = 0
    for (const pill of normalizedPills.value) {
      const w = estimateWidth(pill.label, maxPillWidth)
      if (rowWidth > 0 && rowWidth + gap + w > usableWidth) {
        rows += 1
        rowWidth = w
      } else {
        rowWidth = rowWidth === 0 ? w : rowWidth + gap + w
      }
    }

    const minHeight = width < 640 ? 310 : 270
    const requiredHeight = rows * (pillHeight + gap) + pad * 2 + 44
    return { width, height: Math.max(minHeight, requiredHeight) }
  }

  function stopLoop() {
    if (rafId !== null && typeof window !== 'undefined') {
      window.cancelAnimationFrame(rafId)
    }
    rafId = null
    lastTimestamp = 0
    isMoving.value = false
  }

  function tick(timestamp: number) {
    if (reducedMotion.value) {
      stopLoop()
      return
    }
    if (lastTimestamp === 0) lastTimestamp = timestamp
    const dt = (timestamp - lastTimestamp) / 1000
    lastTimestamp = timestamp

    const result = stepGravityBodies(bodies.value, stageBounds.value, dt)
    if (result.settled) {
      stopLoop()
      return
    }
    rafId = window.requestAnimationFrame(tick)
  }

  function startLoop() {
    if (
      reducedMotion.value ||
      typeof window === 'undefined' ||
      rafId !== null
    ) {
      return
    }
    lastTimestamp = 0
    isMoving.value = true
    rafId = window.requestAnimationFrame(tick)
  }

  function resetBodies() {
    stageBounds.value = measureStage()
    const maxPillWidth = Math.min(
      260,
      Math.max(120, stageBounds.value.width - 16),
    )
    bodies.value = createInitialBodies(
      normalizedPills.value.map((item) => ({
        id: item.id,
        width: estimateWidth(item.label, maxPillWidth),
        height: 44,
      })),
      stageBounds.value,
    )
  }

  function dropPills() {
    hasDropped.value = true
    resetBodies()
    if (!reducedMotion.value) {
      stopLoop()
      startLoop()
    }
  }

  function hopBody(id: string) {
    if (reducedMotion.value) return
    const body = bodies.value.find((item) => item.id === id)
    if (!body) return
    body.vy = -340
    body.vx = body.x < stageBounds.value.width * 0.5 ? 90 : -90
    body.va = 12
    startLoop()
  }

  function onResize() {
    if (reducedMotion.value) return
    stageBounds.value = measureStage()
    for (const body of bodies.value) {
      clampBodyToBounds(body, stageBounds.value)
    }
  }

  const dragHandlers = createGravityDragHandlers({
    reducedMotion,
    stageRef,
    bodies,
    stageBounds,
    startLoop,
  })

  resetBodies()

  watch(
    pills,
    () => {
      resetBodies()
      if (!reducedMotion.value && hasDropped.value) {
        stopLoop()
        startLoop()
      }
    },
    { flush: 'post' },
  )

  onMounted(() => {
    reducedMotion.value = detectReducedMotion()
    if (reducedMotion.value) return
    resetBodies()
    if (typeof window !== 'undefined') {
      window.addEventListener('resize', onResize)
    }
    if (typeof IntersectionObserver !== 'undefined' && stageRef.value) {
      observer = new IntersectionObserver(
        (entries) => {
          if (entries.some((e) => e.isIntersecting) && !hasDropped.value) {
            dropPills()
            observer?.disconnect()
            observer = null
          }
        },
        { threshold: 0.2 },
      )
      observer.observe(stageRef.value)
    } else {
      dropPills()
    }
  })

  onBeforeUnmount(() => {
    stopLoop()
    observer?.disconnect()
    observer = null
    if (typeof window !== 'undefined') {
      window.removeEventListener('resize', onResize)
    }
  })

  return {
    reducedMotion,
    isMoving,
    bodies,
    stageBounds,
    normalizedPills,
    dropPills,
    hopBody,
    ...dragHandlers,
  }
}
