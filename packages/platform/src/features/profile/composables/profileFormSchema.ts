import { toTypedSchema } from '@mts241alikhlash/ui/form'
import {
  optionalField,
  requiredField,
} from '@mts241alikhlash/web-shared/utils/fields'
import * as z from 'zod'
import type { RawProfileData } from '../types'

type StoredContact = Pick<RawProfileData, 'nik' | 'email' | 'phone'>

export const profileFormSchema = (
  stored: () => StoredContact | null | undefined,
) =>
  toTypedSchema(
    z.object({
      name: z
        .string()
        .min(1, 'Nama lengkap wajib diisi')
        .max(100, 'Nama tidak boleh lebih dari 100 karakter.'),
      nik: requiredField('nik', () => stored()?.nik),
      gender: z.enum(['MALE', 'FEMALE'], {
        error: 'Jenis kelamin wajib dipilih',
      }),
      birthPlace: z
        .string()
        .min(1, 'Tempat lahir wajib diisi')
        .max(100, 'Tempat lahir tidak boleh lebih dari 100 karakter.'),
      birthDate: z.string().min(1, 'Tanggal lahir wajib diisi'),
      email: optionalField('email', () => stored()?.email),
      phone: optionalField('phone', () => stored()?.phone),
      bloodTypeId: z.string().optional().or(z.literal('')),
      religionId: z.string().optional().or(z.literal('')),
      maritalStatus: z
        .enum(['SINGLE', 'MARRIED', 'DIVORCED', 'WIDOWED', 'none'])
        .optional()
        .or(z.literal('')),
      kk: z.string().max(16, 'Maksimal 16 digit').optional().or(z.literal('')),
      npwp: z
        .string()
        .max(20, 'Maksimal 20 karakter')
        .optional()
        .or(z.literal('')),
    }),
  )
