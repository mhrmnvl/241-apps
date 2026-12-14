import { z } from 'zod'
import type {
  CreateTeachingAssignmentPayload,
  TeachingAssignment,
  UpdateTeachingAssignmentPayload,
} from '../types'

export const teachingAssignmentFormSchema = z.object({
  employeeId: z
    .string({ error: 'Guru wajib dipilih.' })
    .min(1, 'Guru wajib dipilih.'),
  subjectId: z
    .string({ error: 'Mata pelajaran wajib dipilih.' })
    .min(1, 'Mata pelajaran wajib dipilih.'),
  classroomIds: z.array(z.string()).min(1, 'Pilih minimal satu kelas.'),
  semesterId: z
    .string({ error: 'Semester wajib dipilih.' })
    .min(1, 'Semester wajib dipilih.'),
  passingScore: z
    .string()
    .refine(
      (value) =>
        value === '' ||
        (/^\d+$/.test(value) && Number(value) >= 0 && Number(value) <= 100),
      'KKM harus bilangan bulat 0-100, atau kosongkan untuk mengikuti mata pelajaran.',
    ),
})

export type TeachingAssignmentFormValues = z.output<
  typeof teachingAssignmentFormSchema
>

export function initialTeachingAssignmentFormValues(
  data?: TeachingAssignment | null,
): TeachingAssignmentFormValues {
  return data
    ? {
        employeeId: data.employeeId,
        subjectId: data.subjectId,
        classroomIds: data.classroomId ? [data.classroomId] : [],
        semesterId: data.semesterId,
        passingScore:
          data.passingScore === null || data.passingScore === undefined
            ? ''
            : String(data.passingScore),
      }
    : {
        employeeId: '',
        subjectId: '',
        classroomIds: [],
        semesterId: '',
        passingScore: '',
      }
}

export function toTeachingAssignmentCreatePayload(
  values: TeachingAssignmentFormValues,
): CreateTeachingAssignmentPayload {
  return {
    employeeId: values.employeeId,
    subjectId: values.subjectId,
    semesterId: values.semesterId,
    classroomIds: values.classroomIds,
  }
}

export function toTeachingAssignmentUpdatePayload(
  values: TeachingAssignmentFormValues,
): UpdateTeachingAssignmentPayload {
  return {
    employeeId: values.employeeId,
    subjectId: values.subjectId,
    semesterId: values.semesterId,
    classroomId: values.classroomIds[0] ?? null,
    passingScore:
      values.passingScore === '' ? null : Number(values.passingScore),
  }
}
