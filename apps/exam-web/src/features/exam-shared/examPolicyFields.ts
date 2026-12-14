import type { components } from '@mts241alikhlash/exam-api'
import * as z from 'zod'

export type ExamPolicy = components['schemas']['ExamPolicy']

export type PolicyNumberKey =
  | 'violationLimit'
  | 'focusThresholdMs'
  | 'heartbeatIntervalMs'
  | 'gapRecordedMs'
  | 'gapTokenMs'
  | 'gapViolationFrom'
  | 'tokenSlotSeconds'
  | 'lateToleranceMinutes'
  | 'minSubmitMinutes'
  | 'autoOpenLeadMinutes'
  | 'autoCloseGraceMinutes'

type PolicySwitchKey = 'shuffleQuestions' | 'shuffleChoices' | 'allowWeb'

interface PolicyNumberField {
  key: PolicyNumberKey
  label: string
  suffix: string
  min: number
  max: number
  fallback: number
}

export const POLICY_NUMBER_FIELDS: PolicyNumberField[] = [
  {
    key: 'violationLimit',
    label: 'Batas pelanggaran',
    suffix: '',
    min: 1,
    max: 10,
    fallback: 3,
  },
  {
    key: 'focusThresholdMs',
    label: 'Ambang hilang fokus',
    suffix: ' ms',
    min: 3000,
    max: 60000,
    fallback: 15000,
  },
  {
    key: 'heartbeatIntervalMs',
    label: 'Interval detak sesi',
    suffix: ' ms',
    min: 10000,
    max: 120000,
    fallback: 30000,
  },
  {
    key: 'gapRecordedMs',
    label: 'Jeda tercatat putus',
    suffix: ' ms',
    min: 30000,
    max: 600000,
    fallback: 60000,
  },
  {
    key: 'gapTokenMs',
    label: 'Jeda wajib token ulang',
    suffix: ' ms',
    min: 30000,
    max: 3600000,
    fallback: 300000,
  },
  {
    key: 'gapViolationFrom',
    label: 'Putus ke-berapa jadi pelanggaran',
    suffix: '',
    min: 1,
    max: 5,
    fallback: 2,
  },
  {
    key: 'tokenSlotSeconds',
    label: 'Masa berlaku slot token',
    suffix: ' detik',
    min: 300,
    max: 3600,
    fallback: 900,
  },
  {
    key: 'lateToleranceMinutes',
    label: 'Toleransi terlambat',
    suffix: ' menit',
    min: 0,
    max: 120,
    fallback: 15,
  },
  {
    key: 'minSubmitMinutes',
    label: 'Minimal sebelum kumpul',
    suffix: ' menit',
    min: 0,
    max: 180,
    fallback: 0,
  },
  {
    key: 'autoOpenLeadMinutes',
    label: 'Dibuka otomatis sebelum mulai',
    suffix: ' menit',
    min: 0,
    max: 60,
    fallback: 5,
  },
  {
    key: 'autoCloseGraceMinutes',
    label: 'Ditutup otomatis setelah selesai',
    suffix: ' menit',
    min: 0,
    max: 240,
    fallback: 15,
  },
]

export const POLICY_SWITCH_FIELDS: { key: PolicySwitchKey; label: string }[] = [
  { key: 'shuffleQuestions', label: 'Acak urutan soal' },
  { key: 'shuffleChoices', label: 'Acak urutan pilihan' },
  { key: 'allowWeb', label: 'Izinkan lewat web (SEB)' },
]

const rangeOf = (field: PolicyNumberField) =>
  z.coerce
    .number({ error: `${field.label} wajib diisi` })
    .int(`${field.label} harus bilangan bulat`)
    .min(field.min, `Minimal ${field.min}`)
    .max(field.max, `Maksimal ${field.max}`)

export const examPolicySchema = z.object({
  ...(Object.fromEntries(
    POLICY_NUMBER_FIELDS.map((field) => [field.key, rangeOf(field)]),
  ) as Record<PolicyNumberKey, ReturnType<typeof rangeOf>>),
  shuffleQuestions: z.boolean(),
  shuffleChoices: z.boolean(),
  allowWeb: z.boolean(),
})
