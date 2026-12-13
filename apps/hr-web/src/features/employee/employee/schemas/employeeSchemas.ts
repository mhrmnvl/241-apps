import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const employeeCreateSchema = z.object({
  name: z
    .string()
    .min(1, 'Mohon masukkan nama lengkap guru.')
    .max(100, 'Nama tidak boleh lebih dari 100 karakter.'),
  nik: z
    .string()
    .min(1, 'Nomor Induk Kependudukan (NIK) wajib diisi.')
    .length(16, 'NIK harus berjumlah tepat 16 digit angka.'),
  gender: z.enum(['MALE', 'FEMALE']),
  birthPlace: z
    .string()
    .min(1, 'Kota tempat lahir wajib dicantumkan.')
    .max(100, 'Tempat lahir tidak boleh lebih dari 100 karakter.'),
  birthDate: z.string().min(1, 'Mohon tentukan tanggal lahir guru.'),
  email: z
    .string()
    .max(255, 'Email tidak boleh lebih dari 255 karakter.')
    .email('Format alamat email tidak valid (contoh: nama@email.com).')
    .optional()
    .or(z.literal('')),
  phone: z
    .string()
    .max(15, 'Nomor HP tidak boleh lebih dari 15 digit.')
    .optional()
    .or(z.literal('')),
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
