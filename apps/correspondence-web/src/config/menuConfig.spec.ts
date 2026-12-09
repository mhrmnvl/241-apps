import { computed, ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { correspondenceMenuSections, menuSections } from './menuConfig'

function visibleItems(permissions: string[], roles: string[] = []) {
  const { filteredSections } = useMenuVisibility(correspondenceMenuSections, {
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

describe('correspondence menuConfig', () => {
  it('exports correspondenceMenuSections and menuSections identically with permission codes only', () => {
    expect(menuSections).toBe(correspondenceMenuSections)

    for (const section of correspondenceMenuSections) {
      expect(
        section.allowedRoles,
        `${section.label} must not set allowedRoles`,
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
        }
      }
    }
  })

  it('filters visible menu items strictly by correspondence permission codes', () => {
    expect(visibleUrls(['correspondence-letters.read'])).toEqual([
      '/',
      '/outgoing',
    ])
    expect(visibleUrls(['correspondence-incoming.read'])).toEqual([
      '/',
      '/incoming',
    ])
    expect(visibleUrls(['correspondence-dispositions.read'])).toEqual(['/'])
    expect(
      visibleUrls([
        'correspondence-letters.read',
        'correspondence-incoming.read',
      ]),
    ).toEqual(['/', '/outgoing', '/incoming'])

    const selfServiceItems = visibleItems([
      'correspondence-dispositions.read-own',
      'correspondence-dispositions.update-own',
    ])
    expect(selfServiceItems.map((item) => item.url)).toEqual([
      '/my-dispositions',
    ])
    expect(selfServiceItems.map((item) => item.title)).toEqual([
      'Disposisi Saya',
    ])

    expect(
      visibleUrls([
        'correspondence-letters.read',
        'correspondence-categories.read',
        'correspondence-settings.read',
      ]),
    ).toEqual(['/', '/outgoing', '/templates', '/settings'])

    expect(
      visibleUrls([
        'correspondence-letters.read',
        'correspondence-incoming.read',
        'correspondence-dispositions.read-own',
        'correspondence-categories.read',
        'correspondence-settings.read',
      ]),
    ).toEqual([
      '/',
      '/outgoing',
      '/incoming',
      '/my-dispositions',
      '/templates',
      '/settings',
    ])

    expect(visibleUrls(['students.read-own'])).toEqual([])
  })

  it('uses direct Indonesian labels at most 26 characters without i18n keys', () => {
    const items = correspondenceMenuSections.flatMap((section) => section.items)
    expect(items.map((item) => [item.url, item.title])).toEqual([
      ['/', 'Dasbor'],
      ['/outgoing', 'Surat Keluar'],
      ['/incoming', 'Surat Masuk'],
      ['/my-dispositions', 'Disposisi Saya'],
      ['/templates', 'Kategori & Template'],
      ['/settings', 'Pengaturan'],
    ])

    for (const label of correspondenceMenuSections.flatMap((section) => [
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
