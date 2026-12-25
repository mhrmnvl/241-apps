import { describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { loadFailure } from './loadFailure'

function query(failed: boolean) {
  return {
    isLoadingError: ref(failed),
    isFetching: ref(false),
    refetch: vi.fn(),
  }
}

describe('loadFailure', () => {
  it('reports a failure from any query and retries only the failed ones', () => {
    const classes = query(false)
    const scores = query(true)
    const failure = loadFailure(loadFailure(classes), scores)

    expect(failure.isLoadingError.value).toBe(true)
    failure.refetch()
    expect(scores.refetch).toHaveBeenCalledOnce()
    expect(classes.refetch).not.toHaveBeenCalled()

    scores.isFetching.value = true
    expect(failure.isFetching.value).toBe(true)

    scores.isLoadingError.value = false
    expect(failure.isLoadingError.value).toBe(false)
  })
})
