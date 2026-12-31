import { describe, expect, it } from 'vitest'
import { entryRoad } from './entryYear'

describe('entryRoad', () => {
  it.each([
    [6, '2026-12-28', '2026/2027 2027/2028 2028/2029 2029/2030 2030'],
    [6, '2027-06-30', '2026/2027 2027/2028 2028/2029 2029/2030 2030'],
    [6, '2027-07-01', '2027/2028 2028/2029 2029/2030 2030/2031 2031'],
    [1, '2027-06-30', '2026/2027 2032/2033 2033/2034 2034/2035 2035'],
    [1, '2027-07-01', '2027/2028 2033/2034 2034/2035 2035/2036 2036'],
  ])('leads grade %i on %s along %s', (grade, today, years) => {
    expect(
      entryRoad(grade, today)
        .map(({ year }) => year)
        .join(' '),
    ).toBe(years)
  })

  it('names the class of each year', () => {
    expect(entryRoad(4, '2026-12-28').map(({ text }) => text)).toEqual([
      'Kelas 4 SD atau MI',
      'Masuk MTs, kelas VII',
      'Kelas VIII',
      'Kelas IX',
      'Lulus, lanjut ke MA, SMA, atau SMK',
    ])
  })
})
