// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { readSavedList, saveList } from './savedList'

beforeEach(() => localStorage.clear())
afterEach(() => vi.unstubAllGlobals())

describe('savedList', () => {
  it('gives back what was saved, and nothing at the first visit', () => {
    expect(readSavedList('list')).toEqual([])
    saveList('list', ['a', 'b'])
    expect(readSavedList('list')).toEqual(['a', 'b'])
    saveList('list', [])
    expect(readSavedList('list')).toEqual([])
  })

  it('stays quiet when the browser refuses to store', () => {
    vi.stubGlobal('localStorage', {
      getItem() {
        throw new Error('blocked')
      },
      setItem() {
        throw new Error('blocked')
      },
    })

    expect(() => saveList('list', ['a'])).not.toThrow()
    expect(readSavedList('list')).toEqual([])
  })
})
