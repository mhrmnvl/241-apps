import { describe, expect, it, vi } from 'vitest'
import { useFailedLoads } from './useFailedLoads'

describe('useFailedLoads', () => {
  it('repeats every load that failed and forgets the ones that succeeded', () => {
    const { hasFailedLoad, markFailed, clearFailed, retryFailedLoads } =
      useFailedLoads()
    const loadEvents = vi.fn()
    const loadPeople = vi.fn(() => clearFailed('people'))
    expect(hasFailedLoad.value).toBe(false)

    markFailed('events', loadEvents)
    markFailed('people', loadPeople)
    retryFailedLoads()
    expect(loadEvents).toHaveBeenCalledOnce()
    expect(loadPeople).toHaveBeenCalledOnce()
    expect(hasFailedLoad.value).toBe(true)

    clearFailed('events')
    expect(hasFailedLoad.value).toBe(false)
  })
})
