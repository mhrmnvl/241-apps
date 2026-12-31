// @vitest-environment happy-dom
import { beforeEach, describe, expect, it } from 'vitest'
import { useSavedReadings } from './useSavedReadings'

describe('useSavedReadings', () => {
  beforeEach(() => {
    localStorage.clear()
  })

  it('keeps titles with commas and bars after a reload', () => {
    useSavedReadings().toggle('/news/satu', 'Satu, dua | tiga')
    expect(useSavedReadings().readings.value).toEqual([
      { path: '/news/satu', title: 'Satu, dua | tiga' },
    ])
  })

  it('takes a saved page away on the second press', () => {
    const saved = useSavedReadings()
    saved.toggle('/news/satu', 'Satu')
    expect(saved.isSaved('/news/satu')).toBe(true)
    saved.toggle('/news/satu', 'Satu')
    expect(saved.isSaved('/news/satu')).toBe(false)
    expect(useSavedReadings().readings.value).toEqual([])
  })

  it('keeps the twenty newest and refuses an address outside the site', () => {
    const saved = useSavedReadings()
    for (let index = 1; index <= 21; index += 1) {
      saved.toggle(`/news/${index}`, `Judul ${index}`)
    }
    expect(saved.readings.value).toHaveLength(20)
    expect(saved.readings.value[0]?.title).toBe('Judul 21')
    localStorage.setItem('portal-readings', 'https://jahat.example|Judul')
    expect(useSavedReadings().readings.value).toEqual([])
  })
})
