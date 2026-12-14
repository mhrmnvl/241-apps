import { z } from 'zod'
import type { AcademicYear } from '@/features/academic/academic-year'
import type {
  Classroom,
  CreateClassroomPayload,
  UpdateClassroomPayload,
} from '../types'

function parseCapacity(value: unknown): unknown {
  if (value === '' || value === null || value === undefined) return undefined
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (trimmed === '') return undefined
    const parsed = Number(trimmed)
    return Number.isNaN(parsed) ? value : parsed
  }
  return value
}

export function resolveDefaultClassroomYearId(
  years: readonly Pick<AcademicYear, 'id' | 'isActive'>[],
): string {
  const active = years.find((year) => year.isActive)
  return active ? active.id : (years[0]?.id ?? '')
}

export const classroomFormSchema = z.object({
  academicYearId: z
    .string({ error: 'Tahun ajaran wajib dipilih.' })
    .min(1, 'Tahun ajaran wajib dipilih.'),
  gradeId: z
    .string({ error: 'Tingkat wajib dipilih.' })
    .min(1, 'Tingkat wajib dipilih.'),
  code: z
    .string({ error: 'Nama kelas wajib diisi.' })
    .trim()
    .min(1, 'Nama kelas wajib diisi.')
    .max(20, 'Nama kelas maksimal 20 karakter.'),
  name: z
    .string()
    .trim()
    .max(100, 'Alias tidak boleh lebih dari 100 karakter.')
    .optional()
    .default(''),
  capacity: z.preprocess(
    parseCapacity,
    z
      .number({
        error: (issue) =>
          issue.input === undefined
            ? 'Kapasitas wajib diisi.'
            : 'Kapasitas harus berupa angka.',
      })
      .int('Kapasitas harus bilangan bulat.')
      .min(1, 'Kapasitas minimal 1.')
      .max(100, 'Kapasitas tidak boleh lebih dari 100 siswa.'),
  ),
  isActive: z.boolean().default(true),
})

export type ClassroomFormValues = z.output<typeof classroomFormSchema>

export function initialClassroomFormValues(
  data?: Classroom | null,
  years: readonly Pick<AcademicYear, 'id' | 'isActive'>[] = [],
): ClassroomFormValues {
  return data
    ? {
        academicYearId: data.academicYearId,
        gradeId: data.gradeId,
        code: data.code,
        name: data.name ?? '',
        capacity: data.capacity,
        isActive: data.isActive,
      }
    : {
        academicYearId: resolveDefaultClassroomYearId(years),
        gradeId: '',
        code: '',
        name: '',
        capacity: 30,
        isActive: true,
      }
}

export function toClassroomCreatePayload(
  values: ClassroomFormValues,
): CreateClassroomPayload {
  return {
    academicYearId: values.academicYearId,
    gradeId: values.gradeId,
    code: values.code.trim(),
    name: values.name.trim() ? values.name.trim() : null,
    capacity: values.capacity,
    isActive: values.isActive,
  }
}

export function toClassroomUpdatePayload(
  values: ClassroomFormValues,
): UpdateClassroomPayload {
  return {
    academicYearId: values.academicYearId,
    gradeId: values.gradeId,
    code: values.code.trim(),
    name: values.name.trim() ? values.name.trim() : null,
    capacity: values.capacity,
    isActive: values.isActive,
  }
}
