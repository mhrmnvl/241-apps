import type { Ref } from 'vue'
import {
  clampBodyToBounds,
  type GravityBody,
  type StageBounds,
} from '../utils/gravityPhysics'

interface DragState {
  id: string
  offsetX: number
  offsetY: number
  startX: number
  startY: number
  lastClientX: number
  lastClientY: number
  lastTime: number
  vx: number
  vy: number
}

export function createGravityDragHandlers(params: {
  reducedMotion: Ref<boolean>
  stageRef: Ref<HTMLElement | null>
  bodies: Ref<GravityBody[]>
  stageBounds: Ref<StageBounds>
  startLoop: () => void
}) {
  let dragState: DragState | null = null

  function onPointerDown(event: PointerEvent, id: string) {
    if (params.reducedMotion.value) return
    const body = params.bodies.value.find((item) => item.id === id)
    const stage = params.stageRef.value
    if (!body || !stage) return

    const rect = stage.getBoundingClientRect()
    body.dragging = true
    body.vx = 0
    body.vy = 0

    dragState = {
      id,
      offsetX: event.clientX - rect.left - body.x,
      offsetY: event.clientY - rect.top - body.y,
      startX: event.clientX,
      startY: event.clientY,
      lastClientX: event.clientX,
      lastClientY: event.clientY,
      lastTime: event.timeStamp || performance.now(),
      vx: 0,
      vy: 0,
    }

    const target =
      event.currentTarget instanceof HTMLElement ? event.currentTarget : null
    if (target && typeof target.setPointerCapture === 'function') {
      try {
        target.setPointerCapture(event.pointerId)
      } catch {
        target.focus()
      }
    }
    params.startLoop()
  }

  function onPointerMove(event: PointerEvent) {
    if (!dragState || params.reducedMotion.value) return
    const body = params.bodies.value.find((item) => item.id === dragState?.id)
    const stage = params.stageRef.value
    if (!body || !stage) return

    const rect = stage.getBoundingClientRect()
    body.x = event.clientX - rect.left - dragState.offsetX
    body.y = event.clientY - rect.top - dragState.offsetY
    clampBodyToBounds(body, params.stageBounds.value)

    const now = event.timeStamp || performance.now()
    const dt = Math.max(0.008, (now - dragState.lastTime) / 1000)
    dragState.vx = Math.max(
      -900,
      Math.min(900, (event.clientX - dragState.lastClientX) / dt),
    )
    dragState.vy = Math.max(
      -900,
      Math.min(900, (event.clientY - dragState.lastClientY) / dt),
    )
    dragState.lastClientX = event.clientX
    dragState.lastClientY = event.clientY
    dragState.lastTime = now
  }

  function onPointerUp(event: PointerEvent) {
    if (!dragState) return
    const body = params.bodies.value.find((item) => item.id === dragState?.id)
    const moved =
      Math.hypot(
        event.clientX - dragState.startX,
        event.clientY - dragState.startY,
      ) >= 5
    if (body) {
      body.dragging = false
      if (moved) {
        body.vx = dragState.vx
        body.vy = dragState.vy
      } else {
        body.vy = -260
      }
    }
    dragState = null
    params.startLoop()
  }

  return { onPointerDown, onPointerMove, onPointerUp }
}
