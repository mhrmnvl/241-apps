import { z } from 'zod'
import type { FamilyStatus, Student, UpdateStudentPayload } from '../types'

export type PersonalTextFieldName =
  | 'nis'
  | 'nisn'
  | 'childOrder'
  | 'siblingCount'
  | 'previousSchoolName'
  | 'previousSchoolNpsn'
  | 'previousSchoolAddress'

export const PERSONAL_TEXT_FIELDS: {
  name: PersonalTextFieldName
  label: string
  maxlength: number
  numeric?: boolean
}[] = [
  { name: 'nis', label: 'NIS', maxlength: 20 },
  { name: 'nisn', label: 'NISN', maxlength: 20 },
  { name: 'childOrder', label: 'Anak ke', maxlength: 2, numeric: true },
  {
    name: 'siblingCount',
    label: 'Jumlah saudara',
    maxlength: 2,
    numeric: true,
  },
  { name: 'previousSchoolName', label: 'Sekolah asal', maxlength: 200 },
  { name: 'previousSchoolNpsn', label: 'NPSN sekolah asal', maxlength: 20 },
  {
    name: 'previousSchoolAddress',
    label: 'Alamat sekolah asal',
    maxlength: 255,
  },
]

export const FAMILY_STATUS_OPTIONS: { value: FamilyStatus; label: string }[] = [
  { value: 'BIOLOGICAL', label: 'Anak Kandung' },
  { value: 'STEP', label: 'Anak Tiri' },
  { value: 'ADOPTED', label: 'Anak Angkat' },
]

const limitedText = (max: number) =>
  z.string().max(max, `Maksimal ${max} karakter.`)

const smallCount = z
  .string()
  .regex(/^([0-9]|[12][0-9]|30)?$/, 'Isi angka 0 sampai 30.')

export const studentPersonalSchema = z.object({
  nis: limitedText(20),
  nisn: limitedText(20),
  childOrder: smallCount.refine((value) => value !== '0', 'Mulai dari 1.'),
  siblingCount: smallCount,
  familyStatus: z.union([
    z.literal(''),
    z.enum(['BIOLOGICAL', 'STEP', 'ADOPTED']),
  ]),
  previousSchoolName: limitedText(200),
  previousSchoolNpsn: limitedText(20),
  previousSchoolAddress: limitedText(255),
  admittedAt: z.string(),
  admittedGradeId: z.string(),
})

export type StudentPersonalValues = z.infer<typeof studentPersonalSchema>

export function toStudentPersonalValues(
  student?: Partial<Student>,
): StudentPersonalValues {
  return {
    nis: student?.nis ?? '',
    nisn: student?.nisn ?? '',
    childOrder: student?.childOrder == null ? '' : String(student.childOrder),
    siblingCount:
      student?.siblingCount == null ? '' : String(student.siblingCount),
    familyStatus: student?.familyStatus ?? '',
    previousSchoolName: student?.previousSchoolName ?? '',
    previousSchoolNpsn: student?.previousSchoolNpsn ?? '',
    previousSchoolAddress: student?.previousSchoolAddress ?? '',
    admittedAt: student?.admittedAt?.slice(0, 10) ?? '',
    admittedGradeId: student?.admittedGradeId ?? '',
  }
}

export function toStudentUpdatePayload(
  values: StudentPersonalValues,
): UpdateStudentPayload {
  const optional = (value: string) => value.trim() || null
  const num = (value: string) => (value === '' ? null : Number(value))
  return {
    nis: values.nis || undefined,
    nisn: values.nisn || undefined,
    childOrder: num(values.childOrder),
    siblingCount: num(values.siblingCount),
    familyStatus: values.familyStatus || null,
    previousSchoolName: optional(values.previousSchoolName),
    previousSchoolNpsn: optional(values.previousSchoolNpsn),
    previousSchoolAddress: optional(values.previousSchoolAddress),
    admittedAt: optional(values.admittedAt),
    admittedGradeId: optional(values.admittedGradeId),
  }
}

export const studentCreateSchema = z.object({
  name: z
    .string()
    .trim()
    .min(1, 'Mohon masukkan nama lengkap siswa.')
    .max(100, 'Nama tidak boleh lebih dari 100 karakter.'),
  nik: z
    .string()
    .trim()
    .regex(/^\d{16}$/, 'NIK harus berjumlah tepat 16 digit angka.'),
  gender: z.enum(['MALE', 'FEMALE'], {
    message: 'Silakan pilih jenis kelamin siswa.',
  }),
  birthPlace: z
    .string()
    .trim()
    .min(1, 'Kota tempat lahir wajib dicantumkan.')
    .max(100, 'Tempat lahir tidak boleh lebih dari 100 karakter.'),
  birthDate: z.string().min(1, 'Mohon tentukan tanggal lahir siswa.'),
  email: z
    .string()
    .trim()
    .max(255)
    .email('Format alamat email tidak valid.')
    .optional()
    .or(z.literal('')),
  phone: z.string().trim().max(15).optional().or(z.literal('')),
  nis: z
    .string()
    .trim()
    .min(1, 'NIS wajib diisi.')
    .max(20, 'NIS tidak boleh lebih dari 20 karakter.'),
  nisn: z
    .string()
    .trim()
    .min(1, 'NISN wajib diisi.')
    .max(20, 'NISN tidak boleh lebih dari 20 karakter.'),
  gradeId: z.string().optional().default(''),
  classroomId: z.string().optional().default(''),
})

export type StudentCreateValues = z.infer<typeof studentCreateSchema>
