export interface GravityBox {
  id: string
  width: number
  height: number
}

export interface GravityBody extends GravityBox {
  x: number
  y: number
  vx: number
  vy: number
  angle: number
  va: number
  dragging?: boolean
}

export interface StageBounds {
  width: number
  height: number
}

export interface PhysicsStepOptions {
  gravity?: number
  restitution?: number
  friction?: number
  airDamping?: number
  settleSpeedThreshold?: number
  pad?: number
}

export interface StepResult {
  settled: boolean
  kineticEnergy: number
}

export const DEFAULT_GRAVITY = 1350
export const DEFAULT_RESTITUTION = 0.36
export const DEFAULT_FRICTION = 0.88
export const DEFAULT_AIR_DAMPING = 0.992
export const DEFAULT_SETTLE_SPEED = 10
export const DEFAULT_PAD = 8
export const COLLISION_GAP = 4

export function clampBodyToBounds(
  body: GravityBody,
  bounds: StageBounds,
  pad = DEFAULT_PAD,
): void {
  const minX = pad
  const maxX = Math.max(pad, bounds.width - body.width - pad)
  const minY = pad
  const maxY = Math.max(pad, bounds.height - body.height - pad)

  if (body.x < minX) body.x = minX
  else if (body.x > maxX) body.x = maxX

  if (body.y < minY) body.y = minY
  else if (body.y > maxY) body.y = maxY
}
