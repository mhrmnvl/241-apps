import { computed, ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { menuSections, portalMenuSections } from './menuConfig'

function visibleItems(permissions: string[], roles: string[] = []) {
  const { filteredSections } = useMenuVisibility(portalMenuSections, {
    roles: ref(roles),
    permissions: ref(permissions),
  })
  return computed(() =>
    filteredSections.value.flatMap((section) =>
      section.items.flatMap((item) => item.items ?? [item]),
    ),
  ).value
}

function visibleUrls(permissions: string[], roles: string[] = []) {
  return visibleItems(permissions, roles).map((item) => item.url)
}

describe('portal menuConfig', () => {
  it('exports portalMenuSections and menuSections identically with item-level permissions and zero role rules', () => {
    expect(menuSections).toBe(portalMenuSections)

    for (const section of portalMenuSections) {
      expect(
        section.allowedRoles,
        `${section.label} must not set allowedRoles`,
      ).toBeUndefined()
      expect(
        section.requiredPermission,
        `${section.label} must not block children via section-level requiredPermission`,
      ).toBeUndefined()
      for (const item of section.items) {
        expect(
          item.allowedRoles,
          `${item.title} must not set allowedRoles`,
        ).toBeUndefined()
        const codes = [
          ...(item.requiredPermission ? [item.requiredPermission] : []),
          ...(item.requiredAnyPermission ?? []),
        ]
        expect(
          codes.length,
          `${item.title} must declare permission`,
        ).toBeGreaterThan(0)
        for (const sub of item.items ?? []) {
          expect(
            sub.allowedRoles,
            `${sub.title} must not set allowedRoles`,
          ).toBeUndefined()
          expect(
            sub.requiredPermission ?? sub.requiredAnyPermission?.length,
            `${sub.title} must declare permission`,
          ).toBeTruthy()
        }
      }
    }
  })

  it('filters visible menu items strictly by portal permission codes without blocking Agenda or Galeri', () => {
    expect(visibleUrls(['portal-posts.read'])).toEqual([
      '/admin/news',
      '/admin/articles',
      '/admin/announcements',
    ])
    expect(visibleUrls(['portal-agendas.read'])).toEqual(['/admin/agenda'])
    expect(visibleUrls(['portal-albums.read'])).toEqual(['/admin/gallery'])
    expect(visibleUrls(['portal-settings.read'])).toEqual([
      '/admin/profile',
      '/admin/home',
    ])
    expect(visibleUrls(['portal-pages.read'])).toEqual([
      '/admin/pages',
      '/admin/menu',
    ])
    expect(visibleUrls(['portal-categories.read'])).toEqual([
      '/admin/categories',
    ])
    expect(visibleUrls(['portal-tags.read'])).toEqual(['/admin/tags'])
    expect(visibleUrls(['students.read-own'])).toEqual([])
  })

  it('uses direct Indonesian labels at most 26 characters without i18n keys', () => {
    expect(portalMenuSections.map((section) => section.label)).toEqual([
      'Konten',
      'Pengaturan Portal',
    ])

    const flatLeafPairs = portalMenuSections.flatMap((section) =>
      section.items.flatMap((item) =>
        item.items
          ? item.items.map((sub) => [sub.url, sub.title])
          : [[item.url, item.title]],
      ),
    )

    expect(flatLeafPairs).toEqual([
      ['/admin/news', 'Berita'],
      ['/admin/articles', 'Artikel'],
      ['/admin/announcements', 'Pengumuman'],
      ['/admin/agenda', 'Agenda'],
      ['/admin/gallery', 'Galeri'],
      ['/admin/profile', 'Profil Madrasah'],
      ['/admin/home', 'Beranda'],
      ['/admin/pages', 'Halaman'],
      ['/admin/menu', 'Menu Portal'],
      ['/admin/categories', 'Kategori'],
      ['/admin/tags', 'Tag'],
    ])

    for (const label of portalMenuSections.flatMap((section) => [
      section.label,
      ...section.items.flatMap((item) => [
        item.title,
        ...(item.items ?? []).map((sub) => sub.title),
      ]),
    ])) {
      expect(label.trim().length).toBeGreaterThan(0)
      expect(label).not.toMatch(/^menu\./)
      expect(label.length, `${label} exceeds 26 chars`).toBeLessThanOrEqual(26)
    }
  })
})
