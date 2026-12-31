import { z } from 'zod'
import { DAY_END, DAY_START } from '@/features/landing/utils/dayScene'
import { lines, requiredText } from './formTexts'
import { splitLines } from '../utils/splitLines'

export const MAX_ORGANIZATIONS = 8
export const MAX_MILESTONES = 5
export const MAX_GRADUATES = 6
export const MAX_DAY_ACTIVITIES = 12
export const MAX_LETTERS = 6
export const MAX_LETTER_NEEDS = 6

export function timeText(minute: number): string {
  const hour = String(Math.floor(minute / 60)).padStart(2, '0')
  return `${hour}:${String(minute % 60).padStart(2, '0')}`
}

const FIRST_TIME = timeText(DAY_START)
const LAST_TIME = timeText(DAY_END)

export const organizationsFormSchema = z
  .array(
    z.object({
      name: requiredText('Nama wadah', 60),
      text: requiredText('Penjelasan wadah', 500),
    }),
  )
  .max(MAX_ORGANIZATIONS, `Maksimal ${MAX_ORGANIZATIONS} wadah.`)

export const milestonesFormSchema = z
  .array(
    z.object({
      year: requiredText('Tahun', 20),
      title: requiredText('Judul', 60),
      text: requiredText('Cerita', 400),
    }),
  )
  .max(MAX_MILESTONES, `Maksimal ${MAX_MILESTONES} perhentian.`)

export const graduatesFormSchema = z
  .array(
    z.object({
      name: requiredText('Nama pilihan', 60),
      interest: requiredText('Minat', 100),
      text: requiredText('Penjelasan', 400),
      schools: lines('nama sekolah', 8, 100),
    }),
  )
  .max(MAX_GRADUATES, `Maksimal ${MAX_GRADUATES} pilihan.`)

export const dayActivitiesFormSchema = z
  .array(
    z.object({
      startTime: z
        .string()
        .regex(/^\d{2}:\d{2}$/, 'Jam mulai wajib diisi.')
        .refine(
          (time) => time >= FIRST_TIME && time <= LAST_TIME,
          `Jam harus antara ${FIRST_TIME} dan ${LAST_TIME}.`,
        ),
      title: requiredText('Judul', 40),
      text: requiredText('Penjelasan', 200),
    }),
  )
  .max(MAX_DAY_ACTIVITIES, `Maksimal ${MAX_DAY_ACTIVITIES} kegiatan.`)
  .superRefine((activities, ctx) => {
    const times = activities.map(({ startTime }) => startTime)
    times.forEach((time, index) => {
      if (time === '' || times.indexOf(time) === index) return
      ctx.addIssue({
        code: 'custom',
        message: 'Jam ini sudah dipakai kegiatan lain.',
        path: [index, 'startTime'],
      })
    })
  })

export const lettersFormSchema = z
  .array(
    z.object({
      name: requiredText('Nama surat', 60),
      needs: lines('syarat', MAX_LETTER_NEEDS, 100).refine(
        (needs) => splitLines(needs).length > 0,
        'Tulis minimal satu syarat.',
      ),
    }),
  )
  .max(MAX_LETTERS, `Maksimal ${MAX_LETTERS} surat.`)
