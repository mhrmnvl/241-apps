// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { admissionUrl } from './publicLinks'

describe('admissionUrl', () => {
  it('stays on the site that the visitor is on', () => {
    expect(admissionUrl('mts241alikhlash.sch.id')).toBe(
      'https://admission.mts241alikhlash.sch.id',
    )
    expect(admissionUrl('dev-portal.mts241alikhlash.sch.id')).toBe(
      'https://dev-admission.mts241alikhlash.sch.id',
    )
  })
})
