import { z } from 'zod'
import { downloadsFormSchema, structureFormSchema } from './profileListSchemas'
import {
  dayActivitiesFormSchema,
  lettersFormSchema,
  milestonesFormSchema,
  graduatesFormSchema,
  organizationsFormSchema,
} from './schoolLifeFormSchemas'
import {
  facilitiesFormSchema,
  pillarsFormSchema,
  safetyGuidesFormSchema,
  supportWaysFormSchema,
  uniformsFormSchema,
  videoFormSchema,
  visitFormSchema,
} from './sitePartFormSchemas'

const HERO_SLIDE_BUILTIN_PATTERN =
  /^\/hero\/[a-z0-9_-]+\.(?:webp|png|jpe?g|avif)$/i

export function isSafeCtaUrl(value: string): boolean {
  if (/[\r\n\t\\]/.test(value)) return false
  if (value.startsWith('/')) {
    if (value.startsWith('//')) return false
    try {
      const parsed = new URL(value, 'https://example.invalid')
      return parsed.origin === 'https://example.invalid'
    } catch {
      return false
    }
  }
  try {
    const parsed = new URL(value)
    return parsed.protocol === 'http:' || parsed.protocol === 'https:'
  } catch {
    return false
  }
}

const slideFormSchema = z
  .object({
    fileId: z.string().uuid().nullable(),
    builtInSrc: z
      .string()
      .trim()
      .regex(
        HERO_SLIDE_BUILTIN_PATTERN,
        'Path foto bawaan harus berada di bawah /hero/',
      )
      .nullable(),
    title: z
      .string()
      .trim()
      .min(1, 'Judul foto wajib diisi.')
      .max(100, 'Judul foto maksimal 100 karakter.'),
    caption: z
      .string()
      .trim()
      .max(240, 'Keterangan foto maksimal 240 karakter.'),
    alt: z
      .string()
      .trim()
      .min(1, 'Teks alternatif wajib diisi.')
      .max(200, 'Teks alternatif maksimal 200 karakter.'),
  })
  .refine((slide) => slide.fileId !== null || slide.builtInSrc !== null, {
    message: 'Setiap slide harus memiliki foto unggahan atau foto bawaan.',
    path: ['title'],
  })

const accreditationFormSchema = z
  .object({
    grade: z.string().trim().max(20, 'Peringkat maksimal 20 karakter.'),
    certificateNumber: z
      .string()
      .trim()
      .max(100, 'Nomor sertifikat maksimal 100 karakter.'),
    year: z.string().trim(),
  })
  .superRefine((val, ctx) => {
    const hasMeta = val.certificateNumber.length > 0 || val.year.length > 0
    if (hasMeta && val.grade.length === 0) {
      ctx.addIssue({
        code: 'custom',
        message: 'Peringkat akreditasi wajib diisi.',
        path: ['grade'],
      })
    }
    if (val.year.length > 0) {
      const numeric = Number(val.year)
      if (!/^\d{4}$/.test(val.year) || numeric < 1950 || numeric > 2100) {
        ctx.addIssue({
          code: 'custom',
          message: 'Tahun penetapan harus antara 1950 dan 2100.',
          path: ['year'],
        })
      }
    }
  })

const highlightFormSchema = z.object({
  title: z
    .string()
    .trim()
    .min(1, 'Judul program wajib diisi.')
    .max(100, 'Judul program maksimal 100 karakter.'),
  description: z
    .string()
    .trim()
    .min(1, 'Deskripsi program wajib diisi.')
    .max(400, 'Deskripsi program maksimal 400 karakter.'),
})

export const schoolProfileFormSchema = z.object({
  hero: z.object({
    headline: z
      .string()
      .trim()
      .min(1, 'Judul utama wajib diisi.')
      .max(160, 'Judul utama maksimal 160 karakter.'),
    description: z
      .string()
      .trim()
      .min(1, 'Deskripsi hero wajib diisi.')
      .max(400, 'Deskripsi hero maksimal 400 karakter.'),
    primaryCtaLabel: z
      .string()
      .trim()
      .min(1, 'Label tombol utama wajib diisi.')
      .max(60, 'Label tombol utama maksimal 60 karakter.'),
    primaryCtaUrl: z
      .string()
      .trim()
      .min(1, 'URL tombol utama wajib diisi.')
      .max(300, 'URL tombol utama maksimal 300 karakter.')
      .refine(isSafeCtaUrl, 'Gunakan path / atau URL http/https yang valid.'),
    slides: z.array(slideFormSchema).max(10, 'Maksimal 10 foto keseharian.'),
  }),
  about: z.object({
    principalGreetingTitle: z
      .string()
      .trim()
      .max(120, 'Judul sambutan maksimal 120 karakter.'),
    principalGreetingBody: z
      .string()
      .trim()
      .max(4000, 'Isi sambutan maksimal 4000 karakter.'),
    principalPhotoFileId: z.string().uuid().nullable(),
    history: z
      .string()
      .trim()
      .max(5000, 'Sejarah madrasah maksimal 5000 karakter.'),
    vision: z.string().trim().max(1000, 'Visi maksimal 1000 karakter.'),
    missions: z
      .array(
        z
          .string()
          .trim()
          .min(1, 'Butir misi wajib diisi.')
          .max(400, 'Setiap misi maksimal 400 karakter.'),
      )
      .max(20, 'Maksimal 20 butir misi.'),
    accreditation: accreditationFormSchema,
    serviceHours: z
      .string()
      .trim()
      .max(300, 'Jam layanan maksimal 300 karakter.'),
  }),
  highlights: z
    .array(highlightFormSchema)
    .max(8, 'Maksimal 8 program unggulan.'),
  gravityPills: z
    .array(
      z
        .string()
        .trim()
        .min(1, 'Teks kapsul wajib diisi.')
        .max(50, 'Teks kapsul maksimal 50 karakter.'),
    )
    .max(16, 'Maksimal 16 kapsul sorotan.'),
  structure: structureFormSchema,
  downloads: downloadsFormSchema,
  organizations: organizationsFormSchema,
  milestones: milestonesFormSchema,
  graduates: graduatesFormSchema,
  dayActivities: dayActivitiesFormSchema,
  letters: lettersFormSchema,
  facilities: facilitiesFormSchema,
  uniforms: uniformsFormSchema,
  video: videoFormSchema,
  visit: visitFormSchema,
  pillars: pillarsFormSchema,
  supportWays: supportWaysFormSchema,
  safetyGuides: safetyGuidesFormSchema,
})
