// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { schoolAppUrl } from './publicLinks'

describe('schoolAppUrl', () => {
  it('stays on the site that the visitor is on', () => {
    expect(schoolAppUrl('admission', 'mts241alikhlash.sch.id')).toBe(
      'https://admission.mts241alikhlash.sch.id',
    )
    expect(schoolAppUrl('admission', 'dev-portal.mts241alikhlash.sch.id')).toBe(
      'https://dev-admission.mts241alikhlash.sch.id',
    )
  })
})
