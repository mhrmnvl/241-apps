import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'

export const letterheadFormZod = z.object({
  institutionTitle: z
    .string()
    .trim()
    .min(1, 'Nama lembaga wajib diisi')
    .max(200, 'Maksimal 200 karakter'),
  arabicInstitutionName: z
    .string()
    .trim()
    .min(1, 'Nama lembaga (Arab) wajib diisi')
    .max(200, 'Maksimal 200 karakter'),
  accreditationBar: z.string().trim().max(255, 'Maksimal 255 karakter'),
  institutionCode: z
    .string()
    .trim()
    .min(1, 'Kode lembaga wajib diisi')
    .max(40, 'Maksimal 40 karakter'),
  defaultCity: z
    .string()
    .trim()
    .min(1, 'Kota default wajib diisi')
    .max(80, 'Maksimal 80 karakter'),
  defaultNumberPattern: z
    .string()
    .trim()
    .min(1, 'Pola nomor default wajib diisi')
    .max(120, 'Maksimal 120 karakter'),
  closingMottoArabic: z
    .string()
    .trim()
    .min(1, 'Motto penutup Arab wajib diisi')
    .max(2000, 'Maksimal 2000 karakter'),
})

export const signerFormZod = z.object({
  employeeId: z.string(),
  name: z
    .string()
    .trim()
    .min(1, 'Nama penandatangan wajib diisi')
    .max(150, 'Maksimal 150 karakter'),
  title: z
    .string()
    .trim()
    .min(1, 'Jabatan tampil wajib diisi')
    .max(150, 'Maksimal 150 karakter'),
  nip: z.string().trim().max(50, 'Maksimal 50 karakter'),
  isDefault: z.boolean(),
  isActive: z.boolean(),
})

export type LetterheadFormValues = z.infer<typeof letterheadFormZod>
export type SignerFormValues = z.infer<typeof signerFormZod>

export const letterheadFormSchema = toTypedSchema(letterheadFormZod)
export const signerFormSchema = toTypedSchema(signerFormZod)
