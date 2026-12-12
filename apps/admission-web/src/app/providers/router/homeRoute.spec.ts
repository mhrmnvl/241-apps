import { describe, expect, it } from 'vitest'
import {
  deniedRedirect,
  effectivePermissions,
  resolveHomeRoute,
} from './homeRoute'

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
    expect(deniedRedirect('/registration', staff)).toBe('/admin')
  })

  it('preserves admissions.apply for pure applicants', () => {
    expect(effectivePermissions(['admissions.apply'])).toEqual([
      'admissions.apply',
    ])
  })

  it('returns not-found when denied on own home route to prevent redirect loops', () => {
    expect(deniedRedirect('/registration', [])).toEqual({ name: 'not-found' })
    expect(deniedRedirect('/admin', ['admissions.read'])).toEqual({
      name: 'not-found',
    })
    expect(deniedRedirect('/admin', [])).toBe('/registration')
  })
})
