import { resolveBodyCollisions } from './gravityCollision'
import {
  clampBodyToBounds,
  DEFAULT_AIR_DAMPING,
  DEFAULT_FRICTION,
  DEFAULT_GRAVITY,
  DEFAULT_PAD,
  DEFAULT_RESTITUTION,
  DEFAULT_SETTLE_SPEED,
  type GravityBody,
  type GravityBox,
  type PhysicsStepOptions,
  type StageBounds,
  type StepResult,
} from './gravityPhysicsTypes'

export {
  clampBodyToBounds,
  type GravityBody,
  type GravityBox,
  type PhysicsStepOptions,
  type StageBounds,
  type StepResult,
}

export function createInitialBodies(
  items: GravityBox[],
  bounds: StageBounds,
  pad = DEFAULT_PAD,
): GravityBody[] {
  const usableWidth = Math.max(120, bounds.width - pad * 2)
  const gap = 10
  let cursorX = pad
  let cursorY = pad
  let rowHeight = 0

  return items.map((item, index) => {
    const width = Math.min(item.width, usableWidth)
    if (cursorX > pad && cursorX + width > pad + usableWidth) {
      cursorX = pad
      cursorY += rowHeight + 12
      rowHeight = 0
    }

    const x = Math.min(cursorX, Math.max(pad, bounds.width - width - pad))
    const y = cursorY
    cursorX += width + gap
    rowHeight = Math.max(rowHeight, item.height)

    const dir = index % 2 === 0 ? 1 : -1

    return {
      ...item,
      width,
      x,
      y,
      vx: dir * (16 + (index % 3) * 12),
      vy: 0,
      angle: dir * (2 + (index % 3) * 1.5),
      va: dir * -6,
      dragging: false,
    }
  })
}

export function stepGravityBodies(
  bodies: GravityBody[],
  bounds: StageBounds,
  dtSeconds: number,
  options: PhysicsStepOptions = {},
): StepResult {
  if (bodies.length === 0) {
    return { settled: true, kineticEnergy: 0 }
  }

  const dt = Math.min(Math.max(dtSeconds, 0), 0.04)
  if (dt === 0) {
    return { settled: false, kineticEnergy: 0 }
  }

  const gravity = options.gravity ?? DEFAULT_GRAVITY
  const restitution = options.restitution ?? DEFAULT_RESTITUTION
  const friction = options.friction ?? DEFAULT_FRICTION
  const airDamping = options.airDamping ?? DEFAULT_AIR_DAMPING
  const settleSpeed = options.settleSpeedThreshold ?? DEFAULT_SETTLE_SPEED
  const pad = options.pad ?? DEFAULT_PAD
  const dampingFactor = Math.pow(airDamping, dt * 60)
  const floorY = Math.max(pad, bounds.height - pad)
  const usableWidth = Math.max(80, bounds.width - pad * 2)

  for (const body of bodies) {
    if (body.dragging) continue

    body.vy += gravity * dt
    body.vx *= dampingFactor
    body.vy *= dampingFactor

    body.x += body.vx * dt
    body.y += body.vy * dt
    body.angle = Math.max(-12, Math.min(12, (body.angle + body.va * dt) * 0.96))
    body.va *= 0.9

    if (body.x < pad) {
      body.x = pad
      body.vx = Math.abs(body.vx) * restitution
    } else if (body.x + body.width > bounds.width - pad) {
      body.x = Math.max(pad, bounds.width - pad - body.width)
      body.vx = -Math.abs(body.vx) * restitution
    }

    if (body.y < pad) {
      body.y = pad
      body.vy = Math.abs(body.vy) * restitution * 0.5
    } else if (body.y + body.height >= floorY) {
      body.y = Math.max(pad, floorY - body.height)
      body.vy = Math.abs(body.vy) < 42 ? 0 : -Math.abs(body.vy) * restitution
      body.vx *= friction
    }
  }

  const supported = new Set<string>()
  for (const body of bodies) {
    if (body.y + body.height >= floorY - 1) {
      supported.add(body.id)
    }
  }

  const hasResidualOverlap = resolveBodyCollisions(bodies, {
    bounds,
    pad,
    floorY,
    usableWidth,
    restitution,
    friction,
    dt,
    supported,
  })

  let totalEnergy = 0
  let anyDragging = false
  let allSupported = true

  for (const body of bodies) {
    if (body.dragging) {
      anyDragging = true
      continue
    }
    clampBodyToBounds(body, bounds, pad)

    const isResting =
      body.y + body.height >= floorY - 1 || supported.has(body.id)
    if (!isResting) {
      allSupported = false
    } else if (Math.abs(body.vy) < 28) {
      body.vy = 0
    }

    const speed = Math.hypot(body.vx, body.vy)
    if (!hasResidualOverlap && isResting && speed < settleSpeed) {
      body.vx = 0
      body.vy = 0
      body.va = 0
    }

    totalEnergy += 0.5 * (body.vx * body.vx + body.vy * body.vy)
  }

  const settled =
    !anyDragging &&
    !hasResidualOverlap &&
    allSupported &&
    bodies.every((body) => Math.hypot(body.vx, body.vy) < settleSpeed) &&
    totalEnergy < bodies.length * 12

  if (settled) {
    for (const body of bodies) {
      body.vx = 0
      body.vy = 0
      body.va = 0
    }
    return { settled: true, kineticEnergy: 0 }
  }

  return { settled: false, kineticEnergy: totalEnergy }
}
