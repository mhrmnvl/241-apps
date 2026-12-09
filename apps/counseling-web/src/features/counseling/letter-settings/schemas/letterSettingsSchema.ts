import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type {
  CreateSignerInput,
  UpdateLetterSettingsInput,
  UpdateSignerInput,
} from '../types'

export const letterSettingsFormZod = z.object({
  institutionCode: z
    .string()
    .trim()
    .min(1, 'Kode lembaga wajib diisi')
    .max(40, 'Kode lembaga maksimal 40 karakter'),
  academicYearCode: z
    .string()
    .trim()
    .min(1, 'Kode tahun ajaran wajib diisi')
    .max(20, 'Kode tahun ajaran maksimal 20 karakter'),
  numberPattern: z
    .string()
    .trim()
    .min(1, 'Pola nomor surat wajib diisi')
    .max(120, 'Pola nomor surat maksimal 120 karakter')
    .refine(
      (val) => val.includes('{seq}'),
      'Pola nomor surat wajib mengandung placeholder {seq}',
    ),
  defaultCity: z
    .string()
    .trim()
    .min(1, 'Kota default wajib diisi')
    .max(80, 'Kota default maksimal 80 karakter'),
  arabicInstitutionName: z
    .string()
    .trim()
    .min(1, 'Nama Arab madrasah wajib diisi')
    .max(200, 'Nama Arab maksimal 200 karakter'),
  institutionTitle: z
    .string()
    .trim()
    .min(1, 'Judul kop surat wajib diisi')
    .max(200, 'Judul kop maksimal 200 karakter'),
  addressLines: z
    .string()
    .trim()
    .min(1, 'Alamat kop surat wajib diisi')
    .max(1000, 'Alamat maksimal 1000 karakter'),
  phone: z.string().max(40, 'Nomor telepon maksimal 40 karakter'),
  email: z
    .string()
    .max(150, 'Email maksimal 150 karakter')
    .refine(
      (val) => !val.trim() || z.string().email().safeParse(val.trim()).success,
      'Format email tidak valid',
    ),
  accreditationBar: z
    .string()
    .max(255, 'Baris akreditasi maksimal 255 karakter'),
  closingMottoArabic: z
    .string()
    .trim()
    .min(1, 'Motto penutup Arab wajib diisi')
    .max(1000, 'Motto penutup maksimal 1000 karakter'),
})

export const signerFormZod = z.object({
  employeeId: z.string(),
  userId: z.string(),
  name: z
    .string()
    .trim()
    .min(1, 'Nama penandatangan wajib diisi')
    .max(150, 'Nama penandatangan maksimal 150 karakter'),
  title: z
    .string()
    .trim()
    .min(1, 'Jabatan penandatangan wajib diisi')
    .max(150, 'Jabatan maksimal 150 karakter'),
  nip: z.string().max(50, 'NIP maksimal 50 karakter'),
  roleSlot: z.enum(['PRINCIPAL', 'STUDENT_AFFAIRS', 'COUNSELOR', 'OTHER']),
  isDefault: z.boolean(),
  isActive: z.boolean(),
})

export type LetterSettingsFormValues = z.infer<typeof letterSettingsFormZod>
export type SignerFormValues = z.infer<typeof signerFormZod>

export const letterSettingsFormSchema = toTypedSchema(letterSettingsFormZod)
export const signerFormSchema = toTypedSchema(signerFormZod)

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toUpdateLetterSettingsInput(
  form: LetterSettingsFormValues,
): UpdateLetterSettingsInput {
  return {
    institutionCode: form.institutionCode.trim(),
    academicYearCode: form.academicYearCode.trim(),
    numberPattern: form.numberPattern.trim(),
    defaultCity: form.defaultCity.trim(),
    arabicInstitutionName: form.arabicInstitutionName.trim(),
    institutionTitle: form.institutionTitle.trim(),
    addressLines: form.addressLines.trim(),
    phone: emptyToNull(form.phone),
    email: emptyToNull(form.email),
    accreditationBar: emptyToNull(form.accreditationBar),
    closingMottoArabic: form.closingMottoArabic.trim(),
  }
}

export function toCreateSignerInput(form: SignerFormValues): CreateSignerInput {
  return {
    employeeId: emptyToNull(form.employeeId),
    userId: emptyToNull(form.userId),
    name: form.name.trim(),
    title: form.title.trim(),
    nip: emptyToNull(form.nip),
    roleSlot: form.roleSlot,
    isDefault: form.isDefault,
    isActive: form.isActive,
  }
}

export function toUpdateSignerInput(form: SignerFormValues): UpdateSignerInput {
  return {
    employeeId: emptyToNull(form.employeeId),
    userId: emptyToNull(form.userId),
    name: form.name.trim(),
    title: form.title.trim(),
    nip: emptyToNull(form.nip),
    roleSlot: form.roleSlot,
    isDefault: form.isDefault,
    isActive: form.isActive,
  }
}
