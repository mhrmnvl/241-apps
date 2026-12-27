import { toTypedSchema } from '@mts241alikhlash/ui/form'
import {
  nikSchema,
  optionalField,
} from '@mts241alikhlash/web-shared/utils/fields'
import * as z from 'zod'

export const employeeCreateSchema = z.object({
  name: z
    .string()
    .min(1, 'Mohon masukkan nama lengkap pegawai.')
    .max(100, 'Nama tidak boleh lebih dari 100 karakter.'),
  nik: nikSchema,
  gender: z.enum(['MALE', 'FEMALE']),
  birthPlace: z
    .string()
    .min(1, 'Kota tempat lahir wajib dicantumkan.')
    .max(100, 'Tempat lahir tidak boleh lebih dari 100 karakter.'),
  birthDate: z.string().min(1, 'Mohon tentukan tanggal lahir pegawai.'),
  email: optionalField('email'),
  phone: optionalField('phone'),
  nip: z
    .string()
    .max(20, 'NIP tidak boleh lebih dari 20 karakter.')
    .optional()
    .or(z.literal('')),
  nuptk: z
    .string()
    .max(20, 'NUPTK tidak boleh lebih dari 20 karakter.')
    .optional()
    .or(z.literal('')),
  employmentTypeId: z
    .string()
    .min(1, 'Silakan pilih status kepegawaian saat ini.'),
  positionId: z.string().optional().default(''),
})

export const employeeEditSchema = z.object({
  nip: z
    .string()
    .max(20, 'NIP tidak boleh lebih dari 20 karakter.')
    .optional()
    .or(z.literal('')),
  nuptk: z
    .string()
    .max(20, 'NUPTK tidak boleh lebih dari 20 karakter.')
    .optional()
    .or(z.literal('')),
  employmentTypeId: z
    .string()
    .min(1, 'Silakan pilih status kepegawaian saat ini.'),
  positionId: z.string().optional().default(''),
})

export const employeeCreateTypedSchema = toTypedSchema(employeeCreateSchema)
export const employeeEditTypedSchema = toTypedSchema(employeeEditSchema)
