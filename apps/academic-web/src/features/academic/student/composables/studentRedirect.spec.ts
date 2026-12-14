import { describe, expect, it } from 'vitest'
import { studentProfilePath } from '@/shared/profileRoute'
import { resolvePostCreatePath } from './studentRedirect'

describe('resolvePostCreatePath', () => {
  it('returns studentProfilePath when user has profiles.read and userId exists', () => {
    expect(resolvePostCreatePath('u-123', true)).toBe(
      studentProfilePath('u-123'),
    )
  })

  it('falls back to /student when user lacks profiles.read', () => {
    expect(resolvePostCreatePath('u-123', false)).toBe('/student')
  })

  it('falls back to /student when userId is missing', () => {
    expect(resolvePostCreatePath(undefined, true)).toBe('/student')
    expect(resolvePostCreatePath('', true)).toBe('/student')
  })
})
