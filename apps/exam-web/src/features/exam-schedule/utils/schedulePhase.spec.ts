import { describe, expect, it } from 'vitest'
import { schedulePhase } from './schedulePhase'

describe('schedulePhase', () => {
  it('shows the stage the server gives', () => {
    expect(schedulePhase({ status: 'SCHEDULED', lifecycle: 'OPEN' })).toBe(
      'OPEN',
    )
  })

  it('stays cancelled whatever the stage is', () => {
    expect(schedulePhase({ status: 'CANCELLED', lifecycle: 'OPEN' })).toBe(
      'CANCELLED',
    )
  })
})
