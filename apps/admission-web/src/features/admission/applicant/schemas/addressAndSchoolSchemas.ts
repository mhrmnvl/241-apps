import {
  optionalField,
  postalCodeSchema,
} from '@mts241alikhlash/web-shared/utils/fields'
import * as z from 'zod'
import { currentYear, requiredRtRw } from './commonSchemas'

export const addressSchema = z.object({
  street: z.string().trim().min(1, 'Alamat wajib diisi').max(255),
  rt: requiredRtRw('RT'),
  rw: requiredRtRw('RW'),
  postalCode: postalCodeSchema,
  provinceCode: z.string().min(1, 'Provinsi wajib dipilih'),
  regencyCode: z.string().min(1, 'Kabupaten/Kota wajib dipilih'),
  districtCode: z.string().min(1, 'Kecamatan wajib dipilih'),
  villageCode: z.string().min(1, 'Wilayah wajib dipilih sampai desa/kelurahan'),
  studentResidenceId: z.string().min(1, 'Status tempat tinggal wajib dipilih'),
  travelDistanceId: z.string().min(1, 'Jarak tempat tinggal wajib dipilih'),
  travelTimeId: z.string().min(1, 'Waktu tempuh wajib dipilih'),
  transportationId: z.string().min(1, 'Transportasi wajib dipilih'),
})

export const schoolSchema = z.object({
  previousSchoolName: z
    .string()
    .trim()
    .min(1, 'Nama sekolah asal wajib diisi')
    .max(200),
  previousSchoolNpsn: optionalField('npsn'),
  previousSchoolAddress: z.string().max(255).optional().default(''),
  graduationYear: z
    .string()
    .refine(
      (v) =>
        /^\d{4}$/.test(v) &&
        Number(v) >= currentYear() - 5 &&
        Number(v) <= currentYear() + 1,
      {
        error: (issue) =>
          issue.input
            ? `Tahun lulus harus antara ${currentYear() - 5} dan ${currentYear() + 1}`
            : 'Tahun lulus wajib diisi',
      },
    ),
})
