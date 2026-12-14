import { z } from 'zod'
import type {
  AcademicYearRef,
  CreateSemesterPayload,
  Semester,
  UpdateSemesterPayload,
} from '../types'

function toDateOnly(val?: string | null): string {
  return val ? val.slice(0, 10) : ''
}

export function resolveDefaultAcademicYearId(
  years: readonly AcademicYearRef[],
): string {
  const active = years.find((ay) => ay.isActive)
  return active?.id ?? years[0]?.id ?? ''
}

export function initialSemesterFormValues(
  data: Semester | null | undefined,
  years: readonly AcademicYearRef[],
): SemesterFormValues {
  if (data) {
    return {
      academicYearId: data.academicYearId,
      typeId: data.typeId,
      startDate: toDateOnly(data.startDate),
      endDate: toDateOnly(data.endDate),
    }
  }
  return {
    academicYearId: resolveDefaultAcademicYearId(years),
    typeId: '',
    startDate: '',
    endDate: '',
  }
}

export const semesterFormSchema = z
  .object({
    academicYearId: z
      .string({ error: 'Tahun Ajaran wajib dipilih.' })
      .trim()
      .min(1, 'Tahun Ajaran wajib dipilih.'),
    typeId: z
      .string({ error: 'Semester wajib dipilih.' })
      .trim()
      .min(1, 'Semester wajib dipilih.'),
    startDate: z
      .string({ error: 'Tanggal mulai wajib dipilih.' })
      .trim()
      .min(1, 'Tanggal mulai wajib dipilih.'),
    endDate: z
      .string({ error: 'Tanggal selesai wajib dipilih.' })
      .trim()
      .min(1, 'Tanggal selesai wajib dipilih.'),
  })
  .refine(
    (data) => {
      if (data.startDate && data.endDate) {
        return data.endDate > data.startDate
      }
      return true
    },
    {
      message: 'Tanggal selesai harus setelah tanggal mulai.',
      path: ['endDate'],
    },
  )

export type SemesterFormValues = z.output<typeof semesterFormSchema>

export function toSemesterCreatePayload(
  values: SemesterFormValues,
): CreateSemesterPayload {
  return {
    academicYearId: values.academicYearId.trim(),
    typeId: values.typeId.trim(),
    startDate: values.startDate.trim() || undefined,
    endDate: values.endDate.trim() || undefined,
  }
}

export function toSemesterUpdatePayload(
  values: SemesterFormValues,
): UpdateSemesterPayload {
  return {
    academicYearId: values.academicYearId.trim(),
    typeId: values.typeId.trim(),
    startDate: values.startDate.trim() || undefined,
    endDate: values.endDate.trim() || undefined,
  }
}
