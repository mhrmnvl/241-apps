import * as z from 'zod'
import { LIFE_STATUS } from '../../shared/constants'
import {
  addressOwnerOf,
  isGone,
  nikSchema,
  optionalPostalCodeSchema,
  optionalRtRw,
  phoneSchema,
  resolveOptions,
} from './commonSchemas'
import type { OptionSource } from './commonSchemas'

const parentEntrySchema = z.object({
  relation: z.enum(['FATHER', 'MOTHER', 'GUARDIAN']),
  name: z.string().trim().max(100),
  nik: nikSchema,
  birthPlace: z.string().max(100).optional().default(''),
  birthDate: z.string().optional().default(''),
  phone: phoneSchema,
  occupationId: z.string().optional().default(''),
  educationId: z.string().optional().default(''),
  incomeRangeId: z.string().optional().default(''),
  lifeStatusId: z.string().optional().default(''),
  domicileId: z.string().optional().default(''),
  residenceId: z.string().optional().default(''),
  sameAddressAsStudent: z.boolean().default(true),
  street: z.string().max(255).optional().default(''),
  rt: optionalRtRw('RT'),
  rw: optionalRtRw('RW'),
  postalCode: optionalPostalCodeSchema,
  provinceCode: z.string().optional().default(''),
  regencyCode: z.string().optional().default(''),
  districtCode: z.string().optional().default(''),
  villageCode: z.string().optional().default(''),
  isPrimary: z.boolean(),
})

const GUARDIAN_FIELDS = [
  ['nik', 'NIK wajib diisi untuk wali'],
  ['birthPlace', 'Tempat lahir wajib diisi untuk wali'],
  ['birthDate', 'Tanggal lahir wajib diisi untuk wali'],
  ['occupationId', 'Pekerjaan wajib dipilih untuk wali'],
  ['phone', 'No. HP wajib diisi untuk wali'],
] as const

function yearsAgo(years: number): string {
  const date = new Date()
  date.setFullYear(date.getFullYear() - years)
  return date.toISOString().slice(0, 10)
}

export function parentsSchemaFor(
  lifeStatusesSource: OptionSource,
  part: 'people' | 'addresses' = 'people',
) {
  const entry = parentEntrySchema.superRefine((parent, ctx) => {
    if (part === 'addresses') return
    const lifeStatuses = resolveOptions(lifeStatusesSource)
    const ownParent = parent.relation !== 'GUARDIAN'
    const status = lifeStatuses.find((s) => s.id === parent.lifeStatusId)?.name
    const issue = (path: string, message: string) =>
      ctx.addIssue({ code: 'custom', path: [path], message })

    if (ownParent && !parent.lifeStatusId) {
      issue('lifeStatusId', 'Status wajib dipilih')
    }
    if (!parent.name && !(ownParent && status === LIFE_STATUS.unknown)) {
      issue('name', 'Nama wajib diisi')
    }
    if (
      ownParent &&
      parent.isPrimary &&
      status !== undefined &&
      status !== LIFE_STATUS.alive
    ) {
      issue('lifeStatusId', 'Wali harus masih hidup')
    }
    if (parent.isPrimary) {
      for (const [field, message] of GUARDIAN_FIELDS) {
        if (!parent[field]) issue(field, message)
      }
    } else if (ownParent && status === LIFE_STATUS.alive && !parent.nik) {
      issue('nik', 'NIK wajib diisi')
    }
    if (
      parent.birthDate &&
      (parent.birthDate < '1940-01-01' || parent.birthDate > yearsAgo(15))
    ) {
      issue('birthDate', 'Tanggal lahir tidak valid')
    }
  })

  return z.object({
    parents: z
      .array(entry)
      .min(1, 'Minimal satu orang tua/wali')
      .superRefine((parents, ctx) => {
        const lifeStatuses = resolveOptions(lifeStatusesSource)
        if (part === 'addresses') {
          const owner = addressOwnerOf(parents, lifeStatuses)
          parents.forEach((parent, index) => {
            if (
              parent.relation === owner ||
              parent.sameAddressAsStudent ||
              isGone(lifeStatuses, parent.lifeStatusId)
            ) {
              return
            }
            const issue = (path: string, message: string) =>
              ctx.addIssue({ code: 'custom', path: [index, path], message })
            if (!parent.street.trim()) issue('street', 'Alamat wajib diisi')
            if (!parent.rt) issue('rt', 'RT wajib diisi')
            if (!parent.rw) issue('rw', 'RW wajib diisi')
            if (!/^\d{5}$/.test(parent.postalCode.trim())) {
              issue(
                'postalCode',
                parent.postalCode.trim()
                  ? 'Kode pos harus 5 digit angka'
                  : 'Kode pos wajib diisi',
              )
            }
            if (!parent.provinceCode)
              issue('provinceCode', 'Provinsi wajib dipilih')
            if (!parent.regencyCode) {
              issue('regencyCode', 'Kabupaten/Kota wajib dipilih')
            }
            if (!parent.districtCode)
              issue('districtCode', 'Kecamatan wajib dipilih')
            if (!parent.villageCode) {
              issue(
                'villageCode',
                'Wilayah wajib dipilih sampai desa/kelurahan',
              )
            }
          })
          return
        }
        parents.forEach((parent, index) => {
          if (
            parent.nik &&
            parents.slice(0, index).some((other) => other.nik === parent.nik)
          ) {
            ctx.addIssue({
              code: 'custom',
              path: [index, 'nik'],
              message: 'NIK sama dengan orang tua/wali lain',
            })
          }
        })
      }),
  })
}
