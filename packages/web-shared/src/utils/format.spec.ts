import { describe, expect, it } from 'vitest'
import {
  GENDER_LABELS,
  MONTH_NAMES,
  WEEKDAY_NAMES,
  genderInitial,
} from '../constants/labels'
import {
  formatAction,
  formatBytes,
  formatDate,
  formatDateRange,
  formatDateTime,
  formatDateTimeRange,
  formatHijriDate,
  formatList,
  formatMonthYear,
  formatNumber,
  formatRupiah,
  formatTime,
  formatWeekday,
  toDateInput,
  currentMonthWib,
  currentYearWib,
  todayWib,
  toTimeInput,
  toWibIso,
} from './format'

const T = '2026-12-22T01:00:00Z'
const INVALID = [null, undefined, '', '  ', 'bukan tanggal', '2026-02-30']

describe('formatDate', () => {
  it('prints one fixed text per style', () => {
    expect(formatDate(T)).toBe('22 Des 2026')
    expect(formatDate(T, 'long')).toBe('22 Desember 2026')
    expect(formatDate(T, 'weekday')).toBe('Sel, 22 Des 2026')
    expect(formatDate(T, 'weekdayLong')).toBe('Selasa, 22 Desember 2026')
    expect(formatDate(T, 'numeric')).toBe('22/12/2026')
    expect(formatDate(new Date(T))).toBe('22 Des 2026')
  })

  it('keeps a plain calendar date on its own day', () => {
    expect(formatDate('2026-12-22')).toBe('22 Des 2026')
    expect(formatDate('1948-01-01', 'long')).toBe('1 Januari 1948')
    expect(formatDate('2026-12-07', 'numeric')).toBe('07/12/2026')
  })

  it('names the weekday', () => {
    expect(formatWeekday('2026-12-21T17:30:00Z')).toBe('Selasa')
    expect(formatWeekday('2026-12-27')).toBe('Minggu')
    expect(formatWeekday(null)).toBe('-')
  })

  it('moves an instant after 17.00 UTC to the next day in WIB', () => {
    expect(formatDate('2026-12-21T17:30:00Z')).toBe('22 Des 2026')
  })

  it('prints a dash for missing and unparsable values', () => {
    for (const bad of [
      ...INVALID,
      'Semester 1',
      '2026-13-01T00:00:00Z',
      '2026-02-30T01:00:00Z',
      new Date(Number.NaN),
    ]) {
      expect(formatDate(bad)).toBe('-')
    }
  })
})

describe('formatTime and formatDateTime', () => {
  it('shows the clock in WIB', () => {
    expect(formatTime(T)).toBe('08.00')
    expect(formatTime('2026-12-21T17:05:00Z')).toBe('00.05')
    expect(formatDateTime(T)).toBe('22 Des 2026, 08.00')
    expect(formatDateTime(T, { zone: true })).toBe('22 Des 2026, 08.00 WIB')
    expect(formatDateTime(T, { style: 'long' })).toBe('22 Desember 2026, 08.00')
    expect(formatDateTime('2026-12-21T17:30:00Z')).toBe('22 Des 2026, 00.30')
  })

  it('adds seconds only when asked', () => {
    expect(formatDateTime('2026-12-22T01:00:07Z', { seconds: true })).toBe(
      '22 Des 2026, 08.00.07',
    )
  })

  it('reads a value without an offset as WIB', () => {
    expect(formatDateTime('2026-12-22T08:00')).toBe('22 Des 2026, 08.00')
  })

  it('shows only the date when the value has no clock', () => {
    expect(formatDateTime('2026-12-22', { zone: true })).toBe('22 Des 2026')
  })

  it('accepts a plain clock time', () => {
    expect(formatTime('07:15:00')).toBe('07.15')
    expect(formatTime('24:15')).toBe('-')
  })

  it('prints a dash for missing and unparsable values', () => {
    for (const bad of INVALID) {
      expect(formatTime(bad)).toBe('-')
      expect(formatDateTime(bad, { zone: true })).toBe('-')
    }
  })
})

describe('formatDateRange', () => {
  it('prints one date when both ends share a WIB day', () => {
    expect(formatDateRange(T, '2026-12-22T16:59:00Z')).toBe('22 Des 2026')
    expect(formatDateRange('2026-12-22', '2026-12-22')).toBe('22 Des 2026')
  })

  it('prints both ends in full otherwise', () => {
    expect(formatDateRange('2026-12-01', '2026-12-05')).toBe(
      '1 Des 2026 – 5 Des 2026',
    )
    expect(formatDateRange('2026-12-31', '2027-01-02')).toBe(
      '31 Des 2026 – 2 Jan 2027',
    )
    expect(formatDateRange(T, '2026-12-22T17:00:00Z')).toBe(
      '22 Des 2026 – 23 Des 2026',
    )
  })

  it('prints only the end that exists', () => {
    expect(formatDateRange(null, undefined)).toBe('-')
    expect(formatDateRange('2026-12-22', null)).toBe('22 Des 2026')
    expect(formatDateRange(null, '2026-12-22')).toBe('22 Des 2026')
  })

  it('accepts a date style', () => {
    expect(formatDateRange('2026-12-01', '2026-12-05', 'long')).toBe(
      '1 Desember 2026 – 5 Desember 2026',
    )
  })
})

describe('formatDateTimeRange', () => {
  it('prints a shared WIB day once', () => {
    expect(formatDateTimeRange(T, '2026-12-22T02:30:00Z')).toBe(
      'Sel, 22 Des 2026, 08.00 – 09.30 WIB',
    )
  })

  it('prints both days when the range crosses midnight in WIB', () => {
    expect(formatDateTimeRange(T, '2026-12-22T17:30:00Z', 'weekdayLong')).toBe(
      'Selasa, 22 Desember 2026, 08.00 – Rabu, 23 Desember 2026, 00.30 WIB',
    )
  })

  it('prints a dash when either end is missing', () => {
    expect(formatDateTimeRange(T, null)).toBe('-')
    expect(formatDateTimeRange('bukan tanggal', T)).toBe('-')
  })
})

describe('formatHijriDate', () => {
  it('prints the Umm al-Qura date with Indonesian month names', () => {
    expect(formatHijriDate(new Date('2026-11-19T00:00:00Z'))).toBe(
      '9 Jumadil Akhir 1448 H',
    )
    expect(formatHijriDate('2026-11-19T00:00:00.000Z')).toBe(
      '9 Jumadil Akhir 1448 H',
    )
    expect(formatHijriDate('2026-11-19')).toBe('9 Jumadil Akhir 1448 H')
    expect(formatHijriDate('2026-11-18T17:00:00Z')).toBe(
      '9 Jumadil Akhir 1448 H',
    )
  })

  it('prints a dash for missing and unparsable values', () => {
    for (const bad of INVALID) expect(formatHijriDate(bad)).toBe('-')
  })
})

describe('input helpers', () => {
  it('gives the WIB day and clock', () => {
    expect(todayWib(new Date('2026-12-21T17:30:00Z'))).toBe('2026-12-22')
    expect(todayWib()).toMatch(/^\d{4}-\d{2}-\d{2}$/)
  })

  it('starts the year and the month at midnight in Jakarta', () => {
    const newYear = new Date('2026-12-31T17:00:00Z')
    expect(currentYearWib(newYear)).toBe(2027)
    expect(currentMonthWib(newYear)).toBe(1)
  })

  it('turns a value into the text of an input field', () => {
    expect(toDateInput('2026-12-22')).toBe('2026-12-22')
    expect(toDateInput('2026-12-21T17:30:00Z')).toBe('2026-12-22')
    expect(toTimeInput(T)).toBe('08:00')
    expect(toTimeInput('2026-12-21T17:05:00Z')).toBe('00:05')
    expect(toTimeInput('07:15:00')).toBe('07:15')
    expect(toWibIso('2026-12-22', '08:00')).toBe('2026-12-22T08:00:00+07:00')
  })

  it('gives an empty string for missing and unparsable values', () => {
    for (const bad of INVALID) {
      expect(toDateInput(bad)).toBe('')
      expect(toTimeInput(bad)).toBe('')
    }
    expect(toWibIso('2026-02-30', '08:00')).toBe('')
    expect(toWibIso('2026-12-22', '')).toBe('')
  })
})

describe('numbers', () => {
  it('formats rupiah as Intl prints it', () => {
    expect(formatRupiah(1_500_000)).toMatch(/^Rp\s1\.500\.000$/)
    expect(formatRupiah(0)).toMatch(/^Rp\s0$/)
    expect(formatRupiah(NaN)).toBe('-')
    expect(formatRupiah(null)).toBe('-')
  })

  it('limits decimals and marks missing numbers', () => {
    expect(formatNumber(1234.567)).toBe('1.234,57')
    expect(formatNumber(1234.567, 0)).toBe('1.235')
    expect(formatNumber(80)).toBe('80')
    expect(formatNumber(undefined)).toBe('-')
    expect(formatNumber(Number.POSITIVE_INFINITY)).toBe('-')
  })

  it('says who did something and when, with what is known', () => {
    const at = '2026-12-25T07:30:00Z'
    expect(formatAction('Dibatalkan', 'Dedi', at)).toBe(
      'Dibatalkan oleh Dedi, 25 Des 2026, 14.30',
    )
    expect(formatAction('Dibatalkan', null, at)).toBe(
      'Dibatalkan 25 Des 2026, 14.30',
    )
    expect(formatAction('Dibatalkan', 'Dedi')).toBe('Dibatalkan oleh Dedi')
    expect(formatAction('Dibatalkan', null, null)).toBe('')
  })

  it('scales bytes', () => {
    expect(formatBytes(0)).toBe('0 B')
    expect(formatBytes(1023)).toBe('1.023 B')
    expect(formatBytes(1536)).toBe('1,5 KB')
    expect(formatBytes(5 * 1024 * 1024)).toBe('5 MB')
    expect(formatBytes(1024 * 1024 - 1)).toBe('1 MB')
    expect(formatBytes(null)).toBe('-')
    expect(formatBytes(-1)).toBe('-')
  })
})

describe('lists', () => {
  it('joins every item with "dan"', () => {
    expect(formatList([])).toBe('')
    expect(formatList(['Senin'])).toBe('Senin')
    expect(formatList(['Senin', 'Selasa'])).toBe('Senin dan Selasa')
    expect(formatList(['Senin', 'Selasa', 'Rabu'])).toBe(
      'Senin, Selasa, dan Rabu',
    )
  })
})

describe('labels', () => {
  it('names months, weekdays and genders once', () => {
    expect(formatMonthYear(2026, 12)).toBe('Desember 2026')
    expect(formatMonthYear(2026, 13)).toBe('-')
    expect(MONTH_NAMES).toHaveLength(12)
    expect(WEEKDAY_NAMES[0]).toBe('Minggu')
    expect(WEEKDAY_NAMES[5]).toBe('Jumat')
    expect(genderInitial('MALE')).toBe('L')
    expect(genderInitial('FEMALE')).toBe('P')
    expect(genderInitial(null)).toBe('-')
    expect(GENDER_LABELS).toEqual({ MALE: 'Laki-laki', FEMALE: 'Perempuan' })
  })
})
