import { describe, expect, it } from 'vitest'
import {
  createInitialBodies,
  stepGravityBodies,
  type GravityBody,
  type StageBounds,
} from './gravityPhysics'

function overlaps(a: GravityBody, b: GravityBody): boolean {
  return (
    a.x < b.x + b.width &&
    a.x + a.width > b.x &&
    a.y < b.y + b.height &&
    a.y + a.height > b.y
  )
}

describe('gravityPhysics', () => {
  const bounds: StageBounds = { width: 640, height: 320 }

  it('drops bodies under gravity and settles kinetic energy so RAF halts', () => {
    const bodies = createInitialBodies(
      [
        { id: 'a', width: 120, height: 44 },
        { id: 'b', width: 140, height: 44 },
        { id: 'c', width: 110, height: 44 },
      ],
      bounds,
    )

    const firstStep = stepGravityBodies(bodies, bounds, 1 / 60)
    expect(firstStep.settled).toBe(false)
    expect(firstStep.kineticEnergy).toBeGreaterThan(0)

    let lastStep = firstStep
    for (let i = 0; i < 360; i += 1) {
      lastStep = stepGravityBodies(bodies, bounds, 1 / 60)
      if (lastStep.settled) break
    }

    expect(lastStep.settled).toBe(true)
    expect(lastStep.kineticEnergy).toBeLessThan(1)
    for (const body of bodies) {
      expect(body.y + body.height).toBeGreaterThan(bounds.height - 120)
    }
  })

  it('prevents overlapping bounding boxes and clamps bodies inside stage bounds', () => {
    const bodies = createInitialBodies(
      Array.from({ length: 8 }, (_, index) => ({
        id: `pill-${index}`,
        width: 130,
        height: 44,
      })),
      bounds,
    )

    for (const body of bodies) {
      body.x = 260
      body.y = 40
    }

    for (let i = 0; i < 240; i += 1) {
      stepGravityBodies(bodies, bounds, 1 / 60)
    }

    for (let i = 0; i < bodies.length; i += 1) {
      const a = bodies[i]
      expect(a.x).toBeGreaterThanOrEqual(0)
      expect(a.y).toBeGreaterThanOrEqual(0)
      expect(a.x + a.width).toBeLessThanOrEqual(bounds.width)
      expect(a.y + a.height).toBeLessThanOrEqual(bounds.height)

      for (let j = i + 1; j < bodies.length; j += 1) {
        expect(overlaps(a, bodies[j])).toBe(false)
      }
    }
  })

  it('keeps dragged bodies responsive and settles after release', () => {
    const bodies = createInitialBodies(
      [
        { id: 'a', width: 120, height: 44 },
        { id: 'b', width: 120, height: 44 },
      ],
      bounds,
    )

    bodies[0].dragging = true
    bodies[0].x = 300
    bodies[0].y = 80

    const whileDragging = stepGravityBodies(bodies, bounds, 1 / 60)
    expect(whileDragging.settled).toBe(false)
    expect(bodies[0].x).toBe(300)
    expect(bodies[0].y).toBe(80)

    bodies[0].dragging = false
    bodies[0].vx = 250
    bodies[0].vy = -120

    let finalStep = whileDragging
    for (let i = 0; i < 360; i += 1) {
      finalStep = stepGravityBodies(bodies, bounds, 1 / 60)
      if (finalStep.settled) break
    }

    expect(finalStep.settled).toBe(true)
    expect(overlaps(bodies[0], bodies[1])).toBe(false)
  })

  it('settles cleanly without overlap on narrow mobile width with 12 pills', () => {
    const mobileWidths = [
      240, 260, 180, 220, 150, 255, 195, 210, 165, 250, 140, 230,
    ]
    const mobileBounds: StageBounds = { width: 343, height: 760 }
    const bodies = createInitialBodies(
      mobileWidths.map((width, index) => ({
        id: `m-${index}`,
        width,
        height: 44,
      })),
      mobileBounds,
    )

    let lastStep = stepGravityBodies(bodies, mobileBounds, 1 / 60)
    for (let i = 0; i < 600; i += 1) {
      lastStep = stepGravityBodies(bodies, mobileBounds, 1 / 60)
      if (lastStep.settled) break
    }

    expect(lastStep.settled).toBe(true)
    expect(lastStep.kineticEnergy).toBeLessThan(1)
    for (let i = 0; i < bodies.length; i += 1) {
      const a = bodies[i]
      expect(a.x).toBeGreaterThanOrEqual(0)
      expect(a.y).toBeGreaterThanOrEqual(0)
      expect(a.x + a.width).toBeLessThanOrEqual(mobileBounds.width)
      expect(a.y + a.height).toBeLessThanOrEqual(mobileBounds.height)

      for (let j = i + 1; j < bodies.length; j += 1) {
        expect(overlaps(a, bodies[j])).toBe(false)
      }
    }
  })

  it('falls back to vertical stacking when two wide pills cannot fit side by side', () => {
    const narrowBounds: StageBounds = { width: 343, height: 310 }
    const bodies = createInitialBodies(
      [
        { id: 'wide-1', width: 240, height: 44 },
        { id: 'wide-2', width: 260, height: 44 },
      ],
      narrowBounds,
    )
    bodies[0].x = 8
    bodies[0].y = 100
    bodies[1].x = 75
    bodies[1].y = 100

    let lastStep = stepGravityBodies(bodies, narrowBounds, 1 / 60)
    for (let i = 0; i < 360; i += 1) {
      lastStep = stepGravityBodies(bodies, narrowBounds, 1 / 60)
      if (lastStep.settled) break
    }

    expect(lastStep.settled).toBe(true)
    expect(overlaps(bodies[0], bodies[1])).toBe(false)
  })
})
