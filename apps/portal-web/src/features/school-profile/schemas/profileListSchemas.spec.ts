import { describe, expect, it } from 'vitest'
import { exampleDownloads, exampleStructure } from '../utils/profileExamples'
import {
  downloadsFormSchema,
  roleLevelProblem,
  structureFormSchema,
} from './profileListSchemas'

const FILE_ID = '123e4567-e89b-42d3-a456-426614174000'

function role(id: string, level: number) {
  return { id, name: `Jabatan ${id}`, duty: 'Tugas', level }
}

function rolesOn(level: number, count: number) {
  return Array.from({ length: count }, (_, i) => role(`${level}-${i}`, level))
}

function structurePaths(value: object): string[] {
  const result = structureFormSchema.safeParse(value)
  return (result.error?.issues ?? []).map((issue) => issue.path.join('.'))
}

describe('structure of the school', () => {
  it('may be empty, and the example is whole', () => {
    expect(structurePaths({ roles: [], needs: [] })).toEqual([])
    expect(structurePaths(exampleStructure())).toEqual([])
  })

  it('needs exactly one role at the top and at most four on a lower level', () => {
    const top = role('top', 1)
    expect(roleLevelProblem(rolesOn(2, 1))).toContain('tepat satu')
    expect(roleLevelProblem(rolesOn(1, 2))).toContain('tepat satu')
    expect(roleLevelProblem([top, ...rolesOn(2, 5)])).toContain('Tingkat 2')
    expect(roleLevelProblem([top, ...rolesOn(3, 5)])).toContain('Tingkat 3')
    const full = [top, ...rolesOn(2, 4), ...rolesOn(3, 4)]
    expect(roleLevelProblem(full)).toBeNull()
    expect(structurePaths({ roles: rolesOn(2, 1), needs: [] })).toEqual([
      'roles',
    ])
  })

  it('refuses a need without a role that exists', () => {
    const needs = [
      { label: 'Rapor', roleId: 'top' },
      { label: 'Surat', roleId: 'gone' },
    ]
    expect(structurePaths({ roles: [role('top', 1)], needs })).toEqual([
      'needs.1.roleId',
    ])
  })
})

describe('downloads of the school', () => {
  it('cannot be saved without a file', () => {
    const [example] = exampleDownloads()
    const missing = downloadsFormSchema.safeParse([example])
    expect(missing.error?.issues[0]?.path).toEqual([0, 'fileId'])
    expect(missing.error?.issues[0]?.message).toBe('Pilih berkas PDF dulu.')
    const chosen = [{ ...example, fileId: FILE_ID }]
    expect(downloadsFormSchema.safeParse(chosen).success).toBe(true)
  })

  it('holds at most twelve files', () => {
    const items = (count: number) =>
      Array.from({ length: count }, () => ({
        title: 'Tata tertib',
        description: '',
        fileId: FILE_ID,
      }))
    expect(downloadsFormSchema.safeParse(items(12)).success).toBe(true)
    expect(downloadsFormSchema.safeParse(items(13)).success).toBe(false)
  })
})
