import { describe, expect, it } from 'vitest'
import { effectivePermissions, resolveHomeRoute } from './homeRoute'

describe('admission homeRoute', () => {
  it('sends staff holding admissions.read to /admin', () => {
    expect(resolveHomeRoute(['admissions.read'])).toBe('/admin')
  })

  it('sends applicants to /registration', () => {
    expect(resolveHomeRoute(['admissions.apply'])).toBe('/registration')
  })

  it('strips admissions.apply when admissions.read is present', () => {
    const staff = effectivePermissions([
      'admissions.read',
      'admissions.apply',
      'profiles.read',
    ])
    expect(staff).toEqual(['admissions.read', 'profiles.read'])
    expect(resolveHomeRoute(staff)).toBe('/admin')
  })

  it('preserves admissions.apply for pure applicants', () => {
    expect(effectivePermissions(['admissions.apply'])).toEqual([
      'admissions.apply',
    ])
  })

  it('sends users who can neither apply nor read to not-found', () => {
    expect(resolveHomeRoute([])).toEqual({ name: 'not-found' })
  })
})
