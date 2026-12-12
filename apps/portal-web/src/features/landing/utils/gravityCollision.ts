import {
  COLLISION_GAP,
  clampBodyToBounds,
  type GravityBody,
  type StageBounds,
} from './gravityPhysicsTypes'

interface CollisionParams {
  bounds: StageBounds
  pad: number
  floorY: number
  usableWidth: number
  restitution: number
  friction: number
  dt: number
  supported: Set<string>
}

function resolvePairCollision(
  a: GravityBody,
  b: GravityBody,
  i: number,
  j: number,
  params: CollisionParams,
): boolean {
  const {
    bounds,
    pad,
    floorY,
    usableWidth,
    restitution,
    friction,
    dt,
    supported,
  } = params

  let dx = b.x + b.width * 0.5 - (a.x + a.width * 0.5)
  let dy = b.y + b.height * 0.5 - (a.y + a.height * 0.5)
  if (Math.abs(dx) < 1 && Math.abs(dy) < 1) {
    dx = ((j - i) % 2 === 0 ? 1 : -1) * 8
    dy = -((j - i) % 3) * 4
  }

  const minHalfW = (a.width + b.width) * 0.5 + COLLISION_GAP
  const minHalfH = (a.height + b.height) * 0.5 + COLLISION_GAP
  const overlapX = minHalfW - Math.abs(dx)
  const overlapY = minHalfH - Math.abs(dy)
  if (overlapX <= 0 || overlapY <= 0) return false

  const aBottomPinned =
    Boolean(a.dragging) || a.y + a.height >= floorY - 0.5 || supported.has(a.id)
  const bBottomPinned =
    Boolean(b.dragging) || b.y + b.height >= floorY - 0.5 || supported.has(b.id)
  const aTopPinned = Boolean(a.dragging) || a.y <= pad + 0.5
  const bTopPinned = Boolean(b.dragging) || b.y <= pad + 0.5

  const verticalSqueezed =
    (aBottomPinned && bTopPinned) ||
    (bBottomPinned && aTopPinned) ||
    (aBottomPinned && a.y - overlapY < pad) ||
    (bBottomPinned && b.y - overlapY < pad)

  const signX = dx !== 0 ? (dx > 0 ? 1 : -1) : j % 2 === 0 ? 1 : -1
  const aHorizBlocked =
    Boolean(a.dragging) ||
    (signX > 0 ? a.x <= pad + 0.5 : a.x + a.width >= bounds.width - pad - 0.5)
  const bHorizBlocked =
    Boolean(b.dragging) ||
    (signX > 0 ? b.x + b.width >= bounds.width - pad - 0.5 : b.x <= pad + 0.5)

  const canFitSideBySide = a.width + b.width + COLLISION_GAP <= usableWidth
  const canResolveHoriz = canFitSideBySide && !(aHorizBlocked && bHorizBlocked)

  if (canResolveHoriz && (overlapX < overlapY || verticalSqueezed)) {
    if (aHorizBlocked && !bHorizBlocked) {
      b.x += signX * overlapX
    } else if (bHorizBlocked && !aHorizBlocked) {
      a.x -= signX * overlapX
    } else if (!a.dragging && !b.dragging) {
      a.x -= signX * overlapX * 0.5
      b.x += signX * overlapX * 0.5
    }

    const relVx = b.vx - a.vx
    if (relVx * signX < 0) {
      const impulse = -(1 + restitution) * relVx * 0.5
      if (!a.dragging) a.vx -= impulse
      if (!b.dragging) b.vx += impulse
    }
  } else {
    const signY = dy >= 0 ? 1 : -1
    const aVertPinned =
      Boolean(a.dragging) || (signY > 0 ? aTopPinned : aBottomPinned)
    const bVertPinned =
      Boolean(b.dragging) || (signY > 0 ? bTopPinned : bBottomPinned)

    if (aVertPinned && !bVertPinned) {
      b.y += signY * overlapY
    } else if (bVertPinned && !aVertPinned) {
      a.y -= signY * overlapY
    } else if (!a.dragging && !b.dragging) {
      a.y -= signY * overlapY * 0.5
      b.y += signY * overlapY * 0.5
    }

    if (signY > 0 && bBottomPinned) supported.add(a.id)
    if (signY < 0 && aBottomPinned) supported.add(b.id)

    if (canFitSideBySide && Math.abs(dx) < minHalfW * 0.6) {
      if (!a.dragging) a.vx -= signX * 140 * dt
      if (!b.dragging) b.vx += signX * 140 * dt
    } else {
      if (!a.dragging) a.vx *= friction
      if (!b.dragging) b.vx *= friction
    }

    const relVy = b.vy - a.vy
    if (relVy * signY < 0) {
      const rawImpulse = -(1 + restitution) * relVy * 0.5
      if (!a.dragging) a.vy -= rawImpulse
      if (!b.dragging) b.vy += rawImpulse
      if (Math.abs(relVy) < 48) {
        if (!a.dragging && signY > 0) a.vy = Math.min(a.vy, 0)
        if (!b.dragging && signY < 0) b.vy = Math.min(b.vy, 0)
      }
    }
  }

  if (!a.dragging) clampBodyToBounds(a, bounds, pad)
  if (!b.dragging) clampBodyToBounds(b, bounds, pad)
  return true
}

export function resolveBodyCollisions(
  bodies: GravityBody[],
  params: CollisionParams,
): boolean {
  const order = bodies
    .map((body, idx) => ({ body, idx }))
    .sort((u, v) => v.body.y - u.body.y)
    .map((entry) => entry.idx)

  for (let pass = 0; pass < 12; pass += 1) {
    let anyOverlap = false
    for (let oi = 0; oi < order.length; oi += 1) {
      for (let oj = oi + 1; oj < order.length; oj += 1) {
        const i = order[oi]
        const j = order[oj]
        if (resolvePairCollision(bodies[i], bodies[j], i, j, params)) {
          anyOverlap = true
        }
      }
    }
    if (!anyOverlap) break
  }

  for (let i = 0; i < bodies.length; i += 1) {
    for (let j = i + 1; j < bodies.length; j += 1) {
      const a = bodies[i]
      const b = bodies[j]
      if (
        a.x < b.x + b.width &&
        a.x + a.width > b.x &&
        a.y < b.y + b.height &&
        a.y + a.height > b.y
      ) {
        return true
      }
    }
  }
  return false
}
