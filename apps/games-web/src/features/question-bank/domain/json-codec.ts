import { questionPackSchema } from './types'
import type { ImportPackResult, QuestionPack } from './types'

export function serializeQuestionPack(pack: QuestionPack): string {
  return `${JSON.stringify(pack, null, 2)}\n`
}

export function makePackFilename(title: string): string {
  const slug = title
    .toLowerCase()
    .normalize('NFKD')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
  const base = slug || 'paket-soal'
  return `${base}.241quiz.json`
}

function readRawSchemaVersion(value: unknown): {
  present: boolean
  raw: unknown
} {
  if (typeof value !== 'object' || value === null) {
    return { present: false, raw: undefined }
  }
  if (!('schemaVersion' in value)) {
    return { present: false, raw: undefined }
  }
  return {
    present: true,
    raw: (value as { schemaVersion?: unknown }).schemaVersion,
  }
}

function cloneWithFreshIds(pack: QuestionPack): QuestionPack {
  const now = new Date().toISOString()
  return {
    ...pack,
    id: crypto.randomUUID(),
    updatedAt: now,
    questions: pack.questions.map((question) => ({
      ...question,
      id: crypto.randomUUID(),
    })),
  }
}

export function parseImportedPackJson(
  raw: string,
  existingIds: ReadonlySet<string>,
): ImportPackResult {
  let decoded: unknown
  try {
    decoded = JSON.parse(raw)
  } catch {
    return {
      ok: false,
      error: 'File tidak dapat dibaca sebagai format JSON yang valid.',
    }
  }

  if (typeof decoded !== 'object' || decoded === null) {
    return {
      ok: false,
      error: 'Format paket soal tidak valid: isi JSON harus berupa objek.',
    }
  }

  const versionInfo = readRawSchemaVersion(decoded)
  if (!versionInfo.present) {
    return {
      ok: false,
      error: 'Format paket soal tidak memiliki informasi versi yang valid.',
    }
  }
  if (versionInfo.raw !== 1) {
    return {
      ok: false,
      error: `Versi format paket soal (${String(versionInfo.raw)}) tidak didukung. Hanya versi 1 yang didukung.`,
    }
  }

  const parsed = questionPackSchema.safeParse(decoded)
  if (!parsed.success) {
    const firstIssue = parsed.error.issues[0]
    const detail = firstIssue
      ? firstIssue.message
      : 'Struktur data tidak sesuai'
    return {
      ok: false,
      error: `Format paket soal tidak valid: ${detail}.`,
    }
  }

  const pack = existingIds.has(parsed.data.id)
    ? cloneWithFreshIds(parsed.data)
    : parsed.data

  return { ok: true, pack }
}
