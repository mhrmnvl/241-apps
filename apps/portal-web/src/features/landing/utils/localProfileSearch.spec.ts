import { describe, expect, it } from 'vitest'
import { SAMPLE_TIMETABLE } from '@/test/academicParts'
import type { PublicSchoolProfile } from '../types'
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

  it('finds moved parts and categories at their new place', () => {
    expect(searchLocalProfile(null, 'mading')[0]?.to).toBe('/activities#karya')
    expect(searchLocalProfile(null, 'kunjungan')[0]?.to).toBe(
      '/admission#kunjungan',
    )
    expect(searchLocalProfile(null, 'meja belajar')[0]?.to).toBe(
      '/explore/learn',
    )
  })

  it.each(['salat', 'Sholat', 'subuh', 'magrib', 'imsakiyah'])(
    'leads %s to the prayer times',
    (word) => {
      expect(searchLocalProfile(null, word)[0]).toMatchObject({
        title: 'Jadwal salat',
        to: '/prayer-times',
      })
    },
  )

  it('leads kiblat to the dial and names the news only when there is some', () => {
    expect(searchLocalProfile(null, 'kiblat').map(({ to }) => to)).toContain(
      '/prayer-times#kiblat',
    )
    expect(searchLocalProfile(null, 'kabar')).toEqual([])
    expect(searchLocalProfile(null, 'video')).toEqual([])
    expect(searchLocalProfile(null, 'kabar', ['kabar'])[0]?.to).toBe('/#kabar')
  })

  it('finds a tool of the explore page and leads to it', () => {
    expect(searchLocalProfile(null, 'hafalan')).toEqual([
      {
        id: 'explore-memorization',
        title: 'Susun rencana hafalanmu',
        category: 'Ruang jelajah',
        to: '/explore/daily#memorization',
      },
    ])
    expect(searchLocalProfile(null, 'lentera')[0]?.to).toBe(
      '/explore/play#bermain',
    )
  })

  it('names the parts of the academic app only when they are filled', () => {
    const profile = (filled: object): PublicSchoolProfile => ({
      editorial: {
        hero: {
          headline: '',
          description: '',
          primaryCtaLabel: '',
          primaryCtaUrl: '',
          slides: [],
        },
        about: {},
      },
      academic: {
        classroomCount: 0,
        classrooms: [],
        curricula: [],
        extracurriculars: [],
        grades: [],
        subjectCount: 0,
        ...filled,
      },
      syncedAt: '',
    })
    const placesOf = (filled: object) =>
      ['jadwal', 'persiapan besok', 'prestasi'].map((word) =>
        searchLocalProfile(profile(filled), word)
          .map(({ to }) => to)
          .filter((to) => !to.startsWith('/prayer') && !to.includes('explore')),
      )
    expect(placesOf({})).toEqual([[], [], []])
    expect(
      placesOf({ timetable: SAMPLE_TIMETABLE, achievements: [{ name: 'X' }] }),
    ).toEqual([
      ['/students#jadwal'],
      ['/students#besok'],
      ['/activities#prestasi'],
    ])
  })

  it.each([
    ['ppdb', 'ppdb', '/admission#ppdb'],
    ['perpustakaan', 'perpustakaan', '/students#perpustakaan'],
  ])('names %s only while the page shows it', (word, id, to) => {
    expect(searchLocalProfile(null, word)).toEqual([])
    expect(searchLocalProfile(null, word, [id])[0]?.to).toBe(to)
  })
})
