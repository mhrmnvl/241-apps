import { describe, expect, it } from 'vitest'
import { admissionMenuSections } from './menuConfig'

describe('admission menuConfig', () => {
  it('uses Indonesian labels directly with zero i18n keys', () => {
    const texts: string[] = []
    for (const section of admissionMenuSections) {
      texts.push(section.label)
      for (const item of section.items) {
        texts.push(item.title)
        for (const sub of item.items ?? []) {
          texts.push(sub.title)
        }
      }
    }
    expect(texts.some((t) => t.startsWith('menu.'))).toBe(false)
    expect(admissionMenuSections.map((s) => s.label)).toEqual([
      'Pendaftaran',
      'Admin PSB',
      'Pengaturan',
    ])
  })

  it('gates sections and items strictly by permission codes without allowedRoles', () => {
    for (const section of admissionMenuSections) {
      expect(section.allowedRoles).toBeUndefined()
      expect(section.requiredPermission).toBeTruthy()
      for (const item of section.items) {
        expect(item.allowedRoles).toBeUndefined()
        for (const sub of item.items ?? []) {
          expect(sub.allowedRoles).toBeUndefined()
        }
      }
    }

    const applicant = admissionMenuSections.find((s) => s.key === 'applicant')
    expect(applicant?.requiredPermission).toBe('admissions.apply')
    expect(applicant?.items.map((i) => i.url)).toEqual([
      '/registration',
      '/registration/form',
    ])

    const admin = admissionMenuSections.find((s) => s.key === 'admin-psb')
    expect(admin?.requiredPermission).toBe('admissions.read')
    expect(
      admin?.items.map((i) => [i.title, i.url, i.requiredPermission]),
    ).toEqual([
      ['Dashboard', '/admin', undefined],
      ['Pendaftar', '/admin/applicants', undefined],
      ['Gelombang', '/admin/waves', 'admission-waves.read'],
      ['Pengumuman', '/admin/announcements', 'admission-announcements.read'],
      [
        'Rekening Pembayaran',
        '/admin/bank-accounts',
        'admission-bank-accounts.read',
      ],
      [
        'Jenis Berkas',
        '/admin/document-types',
        'admission-document-types.read',
      ],
      ['Unduhan', '/admin/downloads', 'admission-downloads.read'],
      ['Halaman Depan', '/admin/landing', 'admission-landing.read'],
      [
        'Verifikasi Berkas',
        '/admin/document-reviews',
        'admission-documents.read',
      ],
      [
        'Berkas Susulan',
        '/admin/late-documents',
        'admission-late-documents.read',
      ],
      ['Keputusan', '/admin/decisions', 'admission-decisions.read'],
      ['Daftar Ulang', '/admin/enrollments', 'admission-enrollments.read'],
      ['Pembayaran', '/admin/payments', 'admission-payments.read'],
    ])

    const settings = admissionMenuSections.find((s) => s.key === 'settings')
    expect(settings?.requiredPermission).toBe('profiles.read')
    expect(settings?.items[0]?.title).toBe('Sistem')
    expect(settings?.items[0]?.items?.[0]).toEqual({
      title: 'Profil Saya',
      url: '/profile',
    })
  })
})
