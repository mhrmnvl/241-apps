import { describe, expect, it } from 'vitest'
import { menuSections } from './menuConfig'

describe('menuConfig', () => {
  it('defines all three Indonesian sections without section-level requiredPermission', () => {
    expect(menuSections.map((section) => section.label)).toEqual([
      'Ringkasan',
      'Penilaian',
      'Hasil Belajar',
    ])
    for (const section of menuSections) {
      expect('requiredPermission' in section).toBe(false)
    }
  })

  it('lists all active leaf navigation URLs with Indonesian labels', () => {
    const leaves = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items
          ? item.items.map((sub) => ({ title: sub.title, url: sub.url }))
          : [{ title: item.title, url: item.url }],
      ),
    )

    expect(leaves).toEqual([
      { title: 'Dasbor', url: '/dashboard' },
      { title: 'Daftar Kelas Mengajar', url: '/teaching' },
      {
        title: 'Penugasan Kosong',
        url: '/assessment/empty-teaching-assignments',
      },
      { title: 'Kirim ke RDM', url: '/assessment/rdm-push' },
      {
        title: 'Rapor Digital PERSIS',
        url: '/assessment/persis-report',
      },
      { title: 'Pengaturan Rapor', url: '/settings/report-card' },
      {
        title: 'Pengaturan Rapor Digital',
        url: '/settings/persis-report',
      },
      { title: 'Nilai', url: '/my/scores' },
      { title: 'Kehadiran', url: '/my/absence' },
      { title: 'Sikap', url: '/my/conduct' },
      { title: 'Ekstrakurikuler', url: '/my/extracurricular' },
      { title: 'Kokurikuler', url: '/my/cocurricular' },
      { title: 'Prestasi', url: '/my/achievements' },
      { title: 'Rapor', url: '/my/report-card' },
    ])
  })

  it('scopes operator and student menus to their required permissions', () => {
    const items = menuSections.flatMap((section) => section.items)
    const permissionOf = (url: string) =>
      items.find((entry) => entry.url === url)?.requiredPermission

    expect(permissionOf('/teaching')).toBe('teaching-assignments.read')
    expect(permissionOf('/assessment/empty-teaching-assignments')).toBe(
      'teaching-assignments.delete',
    )
    expect(permissionOf('/assessment/rdm-push')).toBe(
      'assessment-items.rdm-push-all',
    )
    expect(permissionOf('/settings/report-card')).toBe('report-cards.update')
    expect(permissionOf('/assessment/persis-report')).toBe(
      'persis-reports.manage',
    )
    expect(permissionOf('/settings/persis-report')).toBe(
      'persis-reports.manage',
    )
    expect(permissionOf('/my/scores')).toBe('student-scores.read-own')
    expect(permissionOf('/my/absence')).toBe('student-scores.read-own')
    expect(permissionOf('/my/conduct')).toBe('student-scores.read-own')
    expect(permissionOf('/my/extracurricular')).toBe('student-scores.read-own')
    expect(permissionOf('/my/cocurricular')).toBe('student-scores.read-own')
    expect(permissionOf('/my/achievements')).toBe('student-scores.read-own')
    expect(permissionOf('/my/report-card')).toBe('report-cards.read-own')
  })
})
