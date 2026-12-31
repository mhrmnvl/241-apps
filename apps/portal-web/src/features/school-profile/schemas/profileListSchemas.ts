import { z } from 'zod'
import type { SchoolProfileRole } from '../types'

export const MAX_LIST_ITEMS = 12
const MAX_ROLES_ON_LOWER_LEVEL = 4

type Leveled = Pick<SchoolProfileRole, 'level'>

export function countOnLevel(roles: readonly Leveled[], level: number): number {
  return roles.filter((role) => role.level === level).length
}

export function roleLevelProblem(roles: readonly Leveled[]): string | null {
  if (roles.length === 0) return null
  if (countOnLevel(roles, 1) !== 1) {
    return 'Harus ada tepat satu jabatan di tingkat 1.'
  }
  const crowded = [2, 3].find(
    (level) => countOnLevel(roles, level) > MAX_ROLES_ON_LOWER_LEVEL,
  )
  return crowded
    ? `Tingkat ${crowded} paling banyak berisi ${MAX_ROLES_ON_LOWER_LEVEL} jabatan.`
    : null
}

export const structureFormSchema = z
  .object({
    roles: z
      .array(
        z.object({
          id: z.string().min(1),
          name: z
            .string()
            .trim()
            .min(1, 'Nama jabatan wajib diisi.')
            .max(80, 'Nama jabatan maksimal 80 karakter.'),
          duty: z
            .string()
            .trim()
            .min(1, 'Tugas jabatan wajib diisi.')
            .max(300, 'Tugas jabatan maksimal 300 karakter.'),
          level: z.number().int().min(1).max(3),
        }),
      )
      .max(MAX_LIST_ITEMS, `Maksimal ${MAX_LIST_ITEMS} jabatan.`),
    needs: z
      .array(
        z.object({
          label: z
            .string()
            .trim()
            .min(1, 'Nama urusan wajib diisi.')
            .max(60, 'Nama urusan maksimal 60 karakter.'),
          roleId: z.string().min(1, 'Pilih jabatan yang menangani.'),
        }),
      )
      .max(MAX_LIST_ITEMS, `Maksimal ${MAX_LIST_ITEMS} urusan.`),
  })
  .superRefine(({ roles, needs }, ctx) => {
    const problem = roleLevelProblem(roles)
    if (problem) {
      ctx.addIssue({ code: 'custom', message: problem, path: ['roles'] })
    }
    const ids = new Set(roles.map((role) => role.id))
    needs.forEach((need, index) => {
      if (ids.has(need.roleId)) return
      ctx.addIssue({
        code: 'custom',
        message: 'Pilih jabatan yang menangani.',
        path: ['needs', index, 'roleId'],
      })
    })
  })

export const downloadsFormSchema = z
  .array(
    z.object({
      title: z
        .string()
        .trim()
        .min(1, 'Judul unduhan wajib diisi.')
        .max(100, 'Judul unduhan maksimal 100 karakter.'),
      description: z
        .string()
        .trim()
        .max(200, 'Keterangan unduhan maksimal 200 karakter.'),
      fileId: z
        .string()
        .uuid()
        .nullable()
        .refine((id) => id !== null, 'Pilih berkas PDF dulu.'),
    }),
  )
  .max(MAX_LIST_ITEMS, `Maksimal ${MAX_LIST_ITEMS} unduhan.`)
