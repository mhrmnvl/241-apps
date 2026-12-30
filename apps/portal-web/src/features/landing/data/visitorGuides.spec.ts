import { describe, expect, it } from 'vitest'
import { LANDING_SECTIONS } from './landingSections'
import { VISITOR_GUIDES } from './visitorGuides'

describe('VISITOR_GUIDES', () => {
  it('only points to sections on their own pages', () => {
    const sections = LANDING_SECTIONS.map(({ id, path }) => `${path}#${id}`)
    const missing = VISITOR_GUIDES.flatMap(({ links }) => links)
      .map(({ to }) => to)
      .filter((to) => to.includes('#') && !sections.includes(to))
    expect(missing).toEqual([])
  })
})
