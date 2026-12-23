import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'

const ERROR_CODE_MESSAGES: Record<string, string> = {
  PRESET_LOCKED: 'Preset kebijakan untuk ujian ini dikunci oleh jenisnya.',
  TOKEN_MODE_LOCKED: 'Ujian resmi wajib memakai token berputar.',
  FINAL_ADMIN_ONLY: 'Kegiatan ASAS hanya dapat dibuat oleh admin ujian.',
  MIDTERM_OUTSIDE_EVENT:
    'Kegiatan ASTS harus berada di dalam periode ASTS yang sedang aktif.',
  EVENT_REQUIRED:
    'Kegiatan ujian wajib ditautkan ke periode ujian yang sesuai.',
  EVENT_TYPE_NOT_EXAM: 'Periode ujian hanya dapat dibuat untuk ASTS atau ASAS.',
}

export function statusOf(err: unknown): number | undefined {
  return (err as { response?: { status?: number } } | null)?.response?.status
}

export const messageOf = createErrorReader(ERROR_CODE_MESSAGES)
