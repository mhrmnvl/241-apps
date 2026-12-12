import { z } from 'zod'

export const schoolUnitInfoSchema = z.object({
  name: z.string().trim().min(1, 'Nama resmi wajib diisi.'),
  surname: z.string().trim().min(1, 'Nama singkat wajib diisi.'),
  nsm: z.string().trim().min(1, 'NSM wajib diisi.'),
  npsn: z.string().trim().min(1, 'NPSN wajib diisi.'),
  status: z.enum(['PUBLIC', 'PRIVATE']),
  typeId: z.string().nullable().optional(),
  npwp: z.string().trim().min(1, 'NPWP wajib diisi.'),
  phone: z.string().trim().min(1, 'Telepon wajib diisi.'),
  email: z
    .string()
    .trim()
    .min(1, 'Email wajib diisi.')
    .email('Format email tidak valid.'),
  website: z.string().trim().min(1, 'Website wajib diisi.'),
})

const coordinateField = (label: string, bound: number) =>
  z
    .union([z.number(), z.string(), z.null(), z.undefined()])
    .transform((value, ctx): number | null => {
      if (value === null || value === undefined) return null
      const normalized = typeof value === 'string' ? value.trim() : value
      if (normalized === '') return null
      const parsed =
        typeof normalized === 'number' ? normalized : Number(normalized)
      if (!Number.isFinite(parsed)) {
        ctx.addIssue({
          code: 'custom',
          message: `${label} harus berupa angka.`,
        })
        return z.NEVER
      }
      if (parsed < -bound) {
        ctx.addIssue({
          code: 'custom',
          message: `${label} minimal -${bound}.`,
        })
        return z.NEVER
      }
      if (parsed > bound) {
        ctx.addIssue({
          code: 'custom',
          message: `${label} maksimal ${bound}.`,
        })
        return z.NEVER
      }
      return parsed
    })

export const schoolUnitAddressSchema = z
  .object({
    street: z.string().trim().min(1, 'Alamat wajib diisi.'),
    rt: z.string().max(5, 'RT maksimal 5 karakter.').optional().default(''),
    rw: z.string().max(5, 'RW maksimal 5 karakter.').optional().default(''),
    village: z.string().trim().min(1, 'Kelurahan / Desa wajib diisi.'),
    district: z.string().trim().min(1, 'Kecamatan wajib diisi.'),
    city: z.string().trim().min(1, 'Kota / Kabupaten wajib diisi.'),
    province: z.string().trim().min(1, 'Provinsi wajib diisi.'),
    country: z.string().trim().min(1, 'Negara wajib diisi.'),
    postalCode: z.string().trim().min(1, 'Kode Pos wajib diisi.'),
    latitude: coordinateField('Latitude', 90),
    longitude: coordinateField('Longitude', 180),
  })
  .refine((v) => (v.latitude === null) === (v.longitude === null), {
    message:
      'Isi Latitude dan Longitude bersama-sama, atau kosongkan keduanya.',
    path: ['longitude'],
  })

export type SchoolUnitInfoValues = z.infer<typeof schoolUnitInfoSchema>
export type SchoolUnitAddressValues = z.infer<typeof schoolUnitAddressSchema>
