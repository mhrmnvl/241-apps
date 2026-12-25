import { computed, ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { menuSections } from './menuConfig'

function visibleUrls(permissions: string[], roles: string[] = []) {
  const { filteredSections } = useMenuVisibility(menuSections, {
    roles: ref(roles),
    permissions: ref(permissions),
  })
  return computed(() =>
    filteredSections.value.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    ),
  ).value
}

const ALL_INVENTORY_PERMISSIONS = [
  'inventory-assets.read',
  'inventory-loans.read',
  'inventory-approvals.read',
  'inventory-approvals.create',
  'inventory-reference-data.read',
]

describe('inventory menuConfig', () => {
  it('defines Indonesian section and item labels with exact URLs', () => {
    expect(menuSections.map((section) => section.label)).toEqual([
      'Utama',
      'Manajemen Aset',
      'Sirkulasi Aset',
      'Persetujuan',
      'Pengaturan',
    ])

    const allUrls = menuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items ? item.items.map((sub) => sub.url) : [item.url],
      ),
    )

    expect(allUrls).toEqual([
      '/dashboard',
      '/assets',
      '/assets/label-printing',
      '/loans',
      '/history',
      '/approvals',
      '/workflows',
      '/categories',
      '/funding-sources',
      '/locations',
      '/conditions',
      '/statuses',
    ])

    const allTitles = menuSections.flatMap((section) =>
      section.items.flatMap((item) => [
        item.title,
        ...(item.items ?? []).map((sub) => sub.title),
      ]),
    )
    expect(allTitles).toEqual([
      'Dasbor',
      'Daftar Aset',
      'Cetak Label',
      'Peminjaman',
      'Transaksi Peminjaman',
      'Riwayat Sirkulasi',
      'Persetujuan',
      'Daftar Persetujuan',
      'Alur Persetujuan',
      'Referensi',
      'Kategori Aset',
      'Sumber Dana',
      'Daftar Lokasi',
      'Kondisi Aset',
      'Status Aset',
    ])
  })

  it('shows all 12 navigation URLs when full inventory permissions are held', () => {
    expect(visibleUrls(ALL_INVENTORY_PERMISSIONS)).toEqual([
      '/dashboard',
      '/assets',
      '/assets/label-printing',
      '/loans',
      '/history',
      '/approvals',
      '/workflows',
      '/categories',
      '/funding-sources',
      '/locations',
      '/conditions',
      '/statuses',
    ])
  })

  it('gates /workflows behind inventory-approvals.create while showing /approvals on read', () => {
    const readOnly = visibleUrls(['inventory-approvals.read'])
    expect(readOnly).toEqual(['/dashboard', '/approvals'])
    expect(readOnly).not.toContain('/workflows')

    const withCreate = visibleUrls([
      'inventory-approvals.read',
      'inventory-approvals.create',
    ])
    expect(withCreate).toEqual(['/dashboard', '/approvals', '/workflows'])
  })

  it('shows only dashboard and reference items for reference-data-only users', () => {
    expect(visibleUrls(['inventory-reference-data.read'])).toEqual([
      '/dashboard',
      '/categories',
      '/funding-sources',
      '/locations',
      '/conditions',
      '/statuses',
    ])
  })

  it('shows only dashboard when user has no inventory permissions', () => {
    expect(visibleUrls([])).toEqual(['/dashboard'])
  })
})
