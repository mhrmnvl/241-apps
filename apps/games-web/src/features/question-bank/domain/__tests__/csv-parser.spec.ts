import { describe, expect, it } from 'vitest'
import { buildCsvTemplate, parseQuestionsCsv } from '../csv-parser'

describe('parseQuestionsCsv', () => {
  it('parses comma-delimited PG and ISIAN rows from template', () => {
    const result = parseQuestionsCsv(buildCsvTemplate())
    expect(result.errors).toEqual([])
    expect(result.questions.length).toBeGreaterThanOrEqual(2)
    expect(result.questions.some((q) => q.type === 'MULTIPLE_CHOICE')).toBe(
      true,
    )
    expect(result.questions.some((q) => q.type === 'SHORT_ANSWER')).toBe(true)
  })

  it('handles Indonesian Excel semicolon CSV with UTF-8 BOM, CRLF, and quoted newlines', () => {
    const csv =
      '\uFEFFtipe;pertanyaan;opsi_a;opsi_b;opsi_c;opsi_d;jawaban;poin\r\n' +
      'PG;"Ibukota; negara\r\nIndonesia?";Bandung;Jakarta;Surabaya;Medan;b;150\r\n' +
      'ISIAN;"2 + 2 = ?";;;;;4;\r\n'
    const result = parseQuestionsCsv(csv)
    expect(result.errors).toEqual([])
    expect(result.questions).toHaveLength(2)
    expect(result.questions[0]).toMatchObject({
      type: 'MULTIPLE_CHOICE',
      prompt: 'Ibukota; negara\nIndonesia?',
      correctKey: 'B',
      points: 150,
    })
    expect(result.questions[1]).toMatchObject({
      type: 'SHORT_ANSWER',
      answer: '4',
    })
    expect(result.questions[1]?.points).toBeUndefined()
  })

  it('rejects PG row whose correctKey points to an empty option and reports row number', () => {
    const csv =
      'tipe,pertanyaan,opsi_a,opsi_b,opsi_c,opsi_d,jawaban,poin\n' +
      'PG,Benar atau salah?,Benar,Salah,,,C,100\n' +
      'ISIAN,Pertanyaan valid,,,,,Jawaban,100\n'
    const result = parseQuestionsCsv(csv)
    expect(result.questions).toHaveLength(1)
    expect(result.errors).toHaveLength(1)
    expect(result.errors[0]?.rowNumber).toBe(2)
    expect(result.errors[0]?.message).toMatch(/opsi C/i)
  })

  it('rejects non-positive poin and missing required fields without throwing', () => {
    const csv =
      'tipe,pertanyaan,opsi_a,opsi_b,opsi_c,opsi_d,jawaban,poin\n' +
      'ISIAN,Soal tanpa jawaban,,,,,,-10\n' +
      'UNKNOWN,Tipe aneh,,,,,A,100\n'
    const result = parseQuestionsCsv(csv)
    expect(result.questions).toHaveLength(0)
    expect(result.errors).toHaveLength(2)
  })

  it('detects semicolon delimiter after leading blank line and preserves physical Excel row numbers', () => {
    const csv =
      '\r\n' +
      'tipe;pertanyaan;opsi_a;opsi_b;opsi_c;opsi_d;jawaban;poin\r\n' +
      'ISIAN;Baris 3 valid;;;;;Ya;100\r\n' +
      '\r\n' +
      'PG;Baris 5 salah;A1;B1;;;D;100\r\n'
    const result = parseQuestionsCsv(csv)
    expect(result.questions).toHaveLength(1)
    expect(result.errors).toHaveLength(1)
    expect(result.errors[0]?.rowNumber).toBe(5)
  })
})
