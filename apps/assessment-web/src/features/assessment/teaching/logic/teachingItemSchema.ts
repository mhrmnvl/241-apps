import { z } from 'zod'
import {
  ASSESSMENT_TYPE_LABELS,
  type AssessmentItem,
  type AssessmentType,
} from '@/features/assessment/assessment-item'

export const SUMMATIVE_TYPES: AssessmentType[] = [
  'DAILY',
  'ASSIGNMENT',
  'PRACTICAL',
  'MIDTERM',
]

export const teachingItemSchema = z.object({
  type: z.enum(['DAILY', 'ASSIGNMENT', 'PRACTICAL', 'MIDTERM', 'FINAL']),
  name: z.string().trim().min(1, 'Nama penilaian wajib diisi.').max(100),
  material: z.string().max(500).optional(),
  assessmentDate: z.string().optional(),
  maxScore: z.number().min(1, 'Minimal 1.').max(100, 'Maksimal 100.'),
  kktp: z.number().int().min(0).max(100).nullable().optional(),
})

export type TeachingItemFormValues = z.infer<typeof teachingItemSchema>

export function teachingTypeOptions(mode: 'summative' | 'sas') {
  const list: AssessmentType[] = mode === 'sas' ? ['FINAL'] : SUMMATIVE_TYPES
  return list.map((value) => ({
    value,
    label: ASSESSMENT_TYPE_LABELS[value],
  }))
}

export function initialTeachingItemValues(
  mode: 'summative' | 'sas',
  item?: AssessmentItem | null,
  defaultKktp?: number | null,
): TeachingItemFormValues {
  return {
    type: item?.type ?? (mode === 'sas' ? 'FINAL' : 'DAILY'),
    name:
      item?.name ?? (mode === 'sas' ? 'Asesmen Sumatif Akhir Semester' : ''),
    material: item?.material ?? '',
    assessmentDate: item?.assessmentDate?.slice(0, 10) ?? '',
    maxScore: item?.maxScore ?? 100,
    kktp: item?.kktp ?? defaultKktp ?? null,
  }
}
