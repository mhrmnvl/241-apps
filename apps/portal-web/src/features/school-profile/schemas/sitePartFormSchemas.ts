import { z } from 'zod'
import { OUTFIT_NAMES } from '@/shared/outfits'
import { splitLines } from '../utils/splitLines'
import { youtubeId } from '../utils/youtubeId'
import { lines, requiredText } from './formTexts'

export const SCHOOL_BUILDINGS = [
  { value: 'MOSQUE', label: 'Masjid' },
  { value: 'CLASSROOMS', label: 'Ruang kelas' },
  { value: 'LABORATORY', label: 'Laboratorium' },
  { value: 'CLINIC', label: 'UKS' },
  { value: 'LIBRARY', label: 'Perpustakaan' },
  { value: 'OFFICE', label: 'Kantor guru' },
  { value: 'FIELD', label: 'Lapangan' },
  { value: 'CANTEEN', label: 'Kantin' },
] as const

export const OUTFITS = [
  { value: 'NONE', label: 'Belum diatur' },
  ...OUTFIT_NAMES,
] as const

export const WEEKDAYS = [1, 2, 3, 4, 5, 6, 7]
export const PILLAR_COUNT = 3
export const MAX_SUPPORT_WAYS = 4
export const MAX_SAFETY_STEPS = 6
const MAX_VISIT_TIMES = 6
const MAX_VISIT_PEOPLE = 200
const VISIT_TIME = /^(?:[01]\d|2[0-3])[.:][0-5]\d$/

export const facilitiesFormSchema = z
  .array(
    z.object({
      building: z.enum(SCHOOL_BUILDINGS.map(({ value }) => value)),
      name: requiredText('Nama tempat', 40),
      text: requiredText('Penjelasan', 200),
    }),
  )
  .superRefine((facilities, ctx) => {
    const buildings = facilities.map(({ building }) => building)
    buildings.forEach((building, index) => {
      if (buildings.indexOf(building) === index) return
      ctx.addIssue({
        code: 'custom',
        message: 'Bangunan ini sudah dipakai.',
        path: [index, 'building'],
      })
    })
  })

export const uniformsFormSchema = z.array(
  z.enum(OUTFITS.map(({ value }) => value)),
)

export const videoFormSchema = z
  .object({
    address: z.string().trim(),
    title: z.string().trim().max(100, 'Judul maksimal 100 karakter.'),
  })
  .superRefine(({ address, title }, ctx) => {
    if (!address && !title) return
    if (!youtubeId(address)) {
      ctx.addIssue({
        code: 'custom',
        message: 'Tempel alamat satu video dari YouTube.',
        path: ['address'],
      })
    }
    if (!title) {
      ctx.addIssue({
        code: 'custom',
        message: 'Judul wajib diisi.',
        path: ['title'],
      })
    }
  })

export function visitTimes(text: string): string[] {
  return splitLines(text).map((time) => time.replace('.', ':'))
}

function visitProblems(visit: {
  days: number[]
  times: string
  maxPeople: string
}): [field: string, message: string | false][] {
  const times = visitTimes(visit.times)
  const people = Number(visit.maxPeople)
  const isCount =
    Number.isInteger(people) && people >= 1 && people <= MAX_VISIT_PEOPLE
  return [
    ['days', visit.days.length === 0 && 'Pilih minimal satu hari.'],
    ['times', times.length === 0 && 'Tulis minimal satu jam.'],
    [
      'times',
      !times.every((time) => VISIT_TIME.test(time)) &&
        'Tulis jam seperti 08.00, satu per baris.',
    ],
    ['times', new Set(times).size < times.length && 'Ada jam yang sama.'],
    ['maxPeople', !isCount && `Isi angka 1 sampai ${MAX_VISIT_PEOPLE}.`],
  ]
}

export const visitFormSchema = z
  .object({
    days: z.array(z.number().int().min(1).max(7)),
    times: lines('jam', MAX_VISIT_TIMES, 5),
    maxPeople: z.string().trim(),
  })
  .superRefine((visit, ctx) => {
    if (!visit.days.length && !visit.times.trim() && !visit.maxPeople) return
    for (const [field, message] of visitProblems(visit)) {
      if (message) ctx.addIssue({ code: 'custom', message, path: [field] })
    }
  })

export const pillarsFormSchema = z
  .array(
    z.object({
      title: requiredText('Judul', 40),
      text: requiredText('Penjelasan', 250),
    }),
  )
  .refine(
    ({ length }) => length === 0 || length === PILLAR_COUNT,
    'Isi tepat tiga gerbang, atau hapus semuanya.',
  )

function withoutLongNumber(schema: z.ZodString) {
  return schema.refine(
    (text) => !/\p{N}{8}/u.test(text),
    'Jangan tulis nomor rekening atau telepon di sini, supaya tidak ada yang memalsukannya.',
  )
}

export const supportWaysFormSchema = z
  .array(
    z.object({
      title: withoutLongNumber(requiredText('Judul', 40)),
      text: withoutLongNumber(requiredText('Penjelasan', 200)),
    }),
  )
  .max(MAX_SUPPORT_WAYS, `Maksimal ${MAX_SUPPORT_WAYS} cara.`)

const steps = lines('langkah', MAX_SAFETY_STEPS, 200)

export const safetyGuidesFormSchema = z.object({
  victim: steps,
  witness: steps,
  parent: steps,
})
