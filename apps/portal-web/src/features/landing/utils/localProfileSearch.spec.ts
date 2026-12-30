import { describe, expect, it } from 'vitest'
import { searchLocalProfile } from './localProfileSearch'

describe('searchLocalProfile', () => {
  it('finds a section of the students page, also before the profile is loaded', () => {
    expect(searchLocalProfile(null, 'seragam')).toEqual([
      {
        id: 'section-seragam',
        title: 'Seragam',
        category: 'Bagian situs',
        to: '/students#seragam',
      },
    ])
    expect(searchLocalProfile(null, ' ')).toEqual([])
  })

  it('finds a tool of the explore page and leads to it', () => {
    expect(searchLocalProfile(null, 'hafalan')).toEqual([
      {
        id: 'explore-memorization',
        title: 'Susun rencana hafalanmu',
        category: 'Ruang jelajah',
        to: '/explore#memorization',
      },
    ])
    expect(searchLocalProfile(null, 'lentera')[0]?.to).toBe('/explore#bermain')
  })
})
