import { describe, expect, it } from 'vitest'
import { menuSections } from '@/config/menuConfig'
import {
  extractScopedSubjects,
  resolvePackageMenuSections,
} from './usePackageSidebarMenu'

describe('usePackageSidebarMenu helpers', () => {
  it('deduplicates and sorts scoped subjects for non-manager teachers', () => {
    const subjects = extractScopedSubjects({
      all: false,
      pairs: [
        {
          subjectId: 'math',
          subjectName: 'Matematika',
          gradeId: 'g7',
          gradeLevel: 7,
          gradeName: 'VII',
        },
        {
          subjectId: 'math',
          subjectName: 'Matematika',
          gradeId: 'g8',
          gradeLevel: 8,
          gradeName: 'VIII',
        },
        {
          subjectId: 'akidah',
          subjectName: 'Akidah Akhlak',
          gradeId: 'g7',
          gradeLevel: 7,
          gradeName: 'VII',
        },
      ],
    })

    expect(subjects).toEqual([
      { id: 'akidah', name: 'Akidah Akhlak' },
      { id: 'math', name: 'Matematika' },
    ])
    expect(extractScopedSubjects({ all: true, pairs: [] })).toEqual([])
  })

  it('keeps the single Paket Soal table link for operators', () => {
    const resolved = resolvePackageMenuSections(
      menuSections,
      [{ id: 'math', name: 'Matematika' }],
      true,
    )
    const pkgItem = resolved
      .find((section) => section.key === 'bank')!
      .items.find((item) => item.key === 'exam-packages')!

    expect(pkgItem.url).toBe('/exam/packages')
    expect(pkgItem.items).toBeUndefined()
  })

  it('points Paket Soal directly to the single subject for a one-subject teacher', () => {
    const resolved = resolvePackageMenuSections(
      menuSections,
      [{ id: 'math', name: 'Matematika' }],
      false,
    )
    const pkgItem = resolved
      .find((section) => section.key === 'bank')!
      .items.find((item) => item.key === 'exam-packages')!

    expect(pkgItem.url).toBe('/exam/packages/subjects/math')
    expect(pkgItem.items).toBeUndefined()
  })

  it('expands Paket Soal into subject links for a multi-subject teacher', () => {
    const resolved = resolvePackageMenuSections(
      menuSections,
      [
        { id: 'akidah', name: 'Akidah Akhlak' },
        { id: 'fikih', name: 'Fikih' },
      ],
      false,
    )
    const pkgItem = resolved
      .find((section) => section.key === 'bank')!
      .items.find((item) => item.key === 'exam-packages')!

    expect(pkgItem.url).toBe('#')
    expect(pkgItem.items?.map((entry) => [entry.title, entry.url])).toEqual([
      ['Akidah Akhlak', '/exam/packages/subjects/akidah'],
      ['Fikih', '/exam/packages/subjects/fikih'],
    ])
  })
})
