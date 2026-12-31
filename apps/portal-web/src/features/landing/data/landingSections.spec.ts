import { describe, expect, it } from 'vitest'
import { STAMPS } from '@/features/explore/data/stamps'
import { findSection, LANDING_SECTIONS, stampHref } from './landingSections'

describe('LANDING_SECTIONS', () => {
  it('names each part once, also against the tools of the explore pages', () => {
    const ids = [...LANDING_SECTIONS, ...STAMPS].map(({ id }) => id)
    expect(ids.filter((id, at) => ids.indexOf(id) !== at)).toEqual([])
  })

  it('leads the lantern stamp to the corner that explains it', () => {
    expect(stampHref('lantern')).toBe('/explore/play#bermain')
    expect(findSection('unknown')).toBeUndefined()
  })
})
