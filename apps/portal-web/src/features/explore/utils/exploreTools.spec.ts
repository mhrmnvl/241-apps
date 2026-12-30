import { describe, expect, it } from 'vitest'
import { JUZ_30 } from '../data/shortSurahs'
import { createSum } from './mentalMath'
import { splitVerses } from './memorizationPlan'
import { hijriDateOn } from '@/shared/utils/prayerCalendar'
import { SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import { canMove, isSolved, moveTile, shuffleTiles } from './slidingPuzzle'
import { upcomingDays } from './specialDays'
import { scramble } from './wordScramble'

const hijriDate = (day: string) => hijriDateOn(day, SAMPLE_CALENDAR.hijriMonths)

describe('upcomingDays', () => {
  it('counts to the next date of each day, today included', () => {
    const days = upcomingDays('2026-08-17', hijriDate)

    expect(days[0]).toMatchObject({ name: 'Hari Kemerdekaan', daysLeft: 0 })
    expect(days.map(({ daysLeft }) => daysLeft)).toEqual(
      days.map(({ daysLeft }) => daysLeft).sort((a, b) => a - b),
    )
  })

  it('finds the days of the Islamic year across the new year', () => {
    const days = upcomingDays('2026-12-28', hijriDate)

    expect(days.find(({ name }) => name === 'Awal Ramadhan')?.date).toBe(
      '2027-02-08',
    )
    expect(days.find(({ name }) => name === 'Idulfitri')?.date).toBe(
      '2027-03-10',
    )
    expect(days.find(({ name }) => name === 'Hari Kemerdekaan')?.date).toBe(
      '2027-08-17',
    )
  })

  it('leaves out the Islamic days that have no date yet', () => {
    const names = upcomingDays('2026-12-28', () => null).map(({ name }) => name)

    expect(names).toEqual([
      'Hari Pendidikan Nasional',
      'Hari Kemerdekaan',
      'Hari Santri',
      'Hari Guru Nasional',
    ])
  })
})

describe('splitVerses', () => {
  it('goes on in the next surah and loses no verse', () => {
    const surahs = [...JUZ_30].reverse()
    const days = splitVerses(surahs, 5)

    expect(days[0]).toEqual([{ name: 'An-Nas', from: 1, to: 5 }])
    expect(days[1]).toEqual([
      { name: 'An-Nas', from: 6, to: 6 },
      { name: 'Al-Falaq', from: 1, to: 4 },
    ])
    expect(days).toHaveLength(113)
    expect(
      days.flat().reduce((sum, { from, to }) => sum + to - from + 1, 0),
    ).toBe(564)
  })

  it('puts more than one whole surah in a long day', () => {
    expect(
      splitVerses(
        [
          { name: 'A', verses: 3 },
          { name: 'B', verses: 4 },
        ],
        20,
      ),
    ).toEqual([
      [
        { name: 'A', from: 1, to: 3 },
        { name: 'B', from: 1, to: 4 },
      ],
    ])
  })
})

describe('sliding puzzle', () => {
  const solved = [0, 1, 2, 3, 4, 5, 6, 7, 8]

  it('moves only a tile beside the empty place', () => {
    expect(canMove(solved, 5)).toBe(true)
    expect(canMove(solved, 7)).toBe(true)
    expect(canMove(solved, 4)).toBe(false)
    expect(canMove([0, 1, 2, 8, 4, 5, 6, 7, 3], 2)).toBe(false)
    expect(moveTile(solved, 5)).toEqual([0, 1, 2, 3, 4, 8, 6, 7, 5])
    expect(moveTile(solved, 0)).toEqual(solved)
  })

  it('shuffles into something unsolved with every tile still there', () => {
    for (const random of [() => 0, () => 0.5, () => 0.999, Math.random]) {
      const tiles = shuffleTiles(random)
      expect(isSolved(tiles)).toBe(false)
      expect([...tiles].sort((a, b) => a - b)).toEqual(solved)
    }
    expect(isSolved(solved)).toBe(true)
  })
})

describe('scramble', () => {
  it('keeps the letters and never shows the word itself', () => {
    for (const random of [() => 0, () => 0.5, () => 0.999]) {
      const letters = scramble('SANTRI', random)
      expect(letters.join('')).not.toBe('SANTRI')
      expect([...letters].sort().join('')).toBe('AINRST')
    }
  })
})

describe('createSum', () => {
  it('gives four different choices with the right one among them', () => {
    for (let round = 0; round < 40; round += 1) {
      const { answer, choices, text } = createSum(round)
      const [left = 0, sign, right = 0] = text
        .split(' ')
        .map((part) => (/\d/.test(part) ? Number(part) : part))
      const results = {
        '+': Number(left) + Number(right),
        '-': Number(left) - Number(right),
        '×': Number(left) * Number(right),
      }
      expect(results[sign as keyof typeof results]).toBe(answer)
      expect(new Set(choices).size).toBe(4)
      expect(choices).toContain(answer)
      expect(Math.min(...choices)).toBeGreaterThanOrEqual(0)
    }
  })
})
