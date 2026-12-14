import { describe, expect, it } from 'vitest'
import { menuSections } from './menuConfig'

describe('menuConfig', () => {
  it('defines all four Indonesian sections without section-level requiredPermission', () => {
    expect(menuSections.map((section) => section.label)).toEqual([
      'Ringkasan',
      'Penilaian',
      'Presensi Kelas',
      'Milik Saya',
    ])
    for (const section of menuSections) {
      expect('requiredPermission' in section).toBe(false)
    }
  })

  it('lists all 22 legacy leaf navigation URLs with Indonesian labels', () => {
    const leaves = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items
          ? item.items.map((sub) => ({ title: sub.title, url: sub.url }))
          : [{ title: item.title, url: item.url }],
      ),
    )

    expect(leaves).toHaveLength(22)
    expect(leaves.map((leaf) => leaf.url)).toEqual([
      '/dashboard',
      '/assessment/tasks',
      '/assessment/items',
      '/assessment/score-exchange',
      '/assessment/rdm-push',
      '/exam-score',
      '/exam-score/export',
      '/extracurricular/scores',
      '/cocurricular',
      '/class-teacher/report-data',
      '/class-teacher/ledger',
      '/assessment/weights',
      '/report-card/final-scores',
      '/report-card',
      '/report-card/print',
      '/settings/report-card',
      '/settings/rdm',
      '/attendance/input',
      '/attendance/recap',
      '/my/scores',
      '/my/report-card',
      '/my/attendance',
    ])
  })
})
