import { describe, expect, it } from 'vitest'
import { studentProfilePath } from './profileRoute'

describe('studentProfilePath', () => {
  it('builds student profile route for a given userId', () => {
    expect(studentProfilePath('user-123')).toBe('/profile/STUDENT/user-123')
  })

  it('encodes unsafe path characters in userId', () => {
    expect(studentProfilePath('user/123')).toBe('/profile/STUDENT/user%2F123')
  })
})
