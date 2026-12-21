import { detectDelimiter, tokenizeCsvWithRows } from './csv-tokenizer'
import { CHOICE_KEYS } from './types'
import type {
  ChoiceKey,
  CsvParseResult,
  CsvRowError,
  MultipleChoiceOption,
  QuestionItem,
} from './types'

const EXPECTED_HEADERS = [
  'tipe',
  'pertanyaan',
  'opsi_a',
  'opsi_b',
  'opsi_c',
  'opsi_d',
  'jawaban',
  'poin',
] as const

export function buildCsvTemplate(): string {
  const rows = [
    EXPECTED_HEADERS.join(','),
    'PG,"Apa nama proses tumbuhan membuat makanan dengan bantuan cahaya matahari?",Respirasi,Fotosintesis,Transpirasi,Fermentasi,B,100',
    'ISIAN,"Sebutkan nama ibu kota negara Indonesia!",,,,,Jakarta,100',
  ]
  return `${rows.join('\n')}\n`
}

function parseOptionalPoints(
  raw: string,
): { ok: true; value?: number } | { ok: false; message: string } {
  const trimmed = raw.trim()
  if (!trimmed) return { ok: true }
  if (!/^\d+$/.test(trimmed)) {
    return { ok: false, message: 'Kolom poin harus bilangan bulat positif' }
  }
  const value = Number.parseInt(trimmed, 10)
  if (value <= 0) {
    return { ok: false, message: 'Kolom poin harus lebih dari 0' }
  }
  return { ok: true, value }
}

function isChoiceKey(value: string): value is ChoiceKey {
  return (CHOICE_KEYS as readonly string[]).includes(value)
}

function parseRow(
  cells: string[],
  rowNumber: number,
): { ok: true; question: QuestionItem } | { ok: false; error: CsvRowError } {
  const get = (idx: number): string => (cells[idx] ?? '').trim()
  const rawType = get(0).toUpperCase()
  const prompt = get(1)
  const answer = get(6)
  const pointsCheck = parseOptionalPoints(get(7))

  if (!prompt) {
    return { ok: false, error: { rowNumber, message: 'Pertanyaan kosong' } }
  }
  if (!pointsCheck.ok) {
    return { ok: false, error: { rowNumber, message: pointsCheck.message } }
  }

  if (rawType === 'ISIAN' || rawType === 'SHORT_ANSWER') {
    if (!answer) {
      return {
        ok: false,
        error: { rowNumber, message: 'Kunci jawaban isian wajib diisi' },
      }
    }
    return {
      ok: true,
      question: {
        id: crypto.randomUUID(),
        type: 'SHORT_ANSWER',
        prompt,
        answer,
        ...(pointsCheck.value !== undefined
          ? { points: pointsCheck.value }
          : {}),
      },
    }
  }

  if (rawType === 'PG' || rawType === 'MULTIPLE_CHOICE') {
    const options: MultipleChoiceOption[] = []
    CHOICE_KEYS.forEach((key, idx) => {
      const text = get(2 + idx)
      if (text) options.push({ key, text })
    })
    if (options.length < 2) {
      return {
        ok: false,
        error: { rowNumber, message: 'Pilihan ganda minimal memiliki 2 opsi' },
      }
    }
    const key = answer.toUpperCase()
    if (!isChoiceKey(key)) {
      return {
        ok: false,
        error: {
          rowNumber,
          message: 'Jawaban pilihan ganda harus berupa huruf A, B, C, atau D',
        },
      }
    }
    if (!options.some((opt) => opt.key === key)) {
      return {
        ok: false,
        error: {
          rowNumber,
          message: `Kunci jawaban mengarah ke opsi ${key} yang kosong`,
        },
      }
    }
    return {
      ok: true,
      question: {
        id: crypto.randomUUID(),
        type: 'MULTIPLE_CHOICE',
        prompt,
        options,
        correctKey: key,
        ...(pointsCheck.value !== undefined
          ? { points: pointsCheck.value }
          : {}),
      },
    }
  }

  return {
    ok: false,
    error: {
      rowNumber,
      message: `Tipe "${rawType || '(kosong)'}" tidak dikenal; gunakan PG atau ISIAN`,
    },
  }
}

export function parseQuestionsCsv(raw: string): CsvParseResult {
  const normalized = raw
    .replace(/^\uFEFF/, '')
    .replace(/\r\n/g, '\n')
    .replace(/\r/g, '\n')
  const firstNonEmptyLine =
    normalized.split('\n').find((line) => line.trim().length > 0) ?? ''
  const delimiter = detectDelimiter(firstNonEmptyLine)
  const rows = tokenizeCsvWithRows(normalized, delimiter).filter(({ cells }) =>
    cells.some((cell) => cell.trim().length > 0),
  )

  if (rows.length === 0) {
    return {
      questions: [],
      errors: [{ rowNumber: 1, message: 'File CSV kosong' }],
    }
  }

  const headerRow = rows[0]
  const header = (headerRow?.cells ?? []).map((cell) =>
    cell.trim().toLowerCase(),
  )
  const headerValid = EXPECTED_HEADERS.every((col, idx) => header[idx] === col)
  if (!headerValid) {
    return {
      questions: [],
      errors: [
        {
          rowNumber: headerRow?.rowNumber ?? 1,
          message: `Header CSV harus: ${EXPECTED_HEADERS.join(', ')}`,
        },
      ],
    }
  }

  const questions: QuestionItem[] = []
  const errors: CsvRowError[] = []
  for (let i = 1; i < rows.length; i += 1) {
    const entry = rows[i]
    if (!entry) continue
    const parsed = parseRow(entry.cells, entry.rowNumber)
    if (parsed.ok) questions.push(parsed.question)
    else errors.push(parsed.error)
  }
  return { questions, errors }
}
