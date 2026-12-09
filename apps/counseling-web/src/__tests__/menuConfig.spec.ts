import { computed, ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { menuSections } from '@/config/menuConfig'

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

const VALID_MENU_PERMISSIONS = new Set([
  'counseling-dashboard.read',
  'counseling-incidents.read',
  'counseling-cases.read',
  'counseling-gate-passes.read',
  'counseling-letters.read',
  'counseling-activities.read',
  'counseling-ethics.read',
  'counseling-letters.settings',
])

const ALL_COUNSELING_READ_PERMISSIONS = Array.from(VALID_MENU_PERMISSIONS)

const READ_ONLY_STAFF_PERMISSIONS = [
  'counseling-dashboard.read',
  'counseling-incidents.read',
  'counseling-cases.read',
  'counseling-gate-passes.read',
  'counseling-letters.read',
  'counseling-activities.read',
  'counseling-ethics.read',
]

describe('counseling menuConfig', () => {
  it('defines exactly 9 items with unique keys, unique URLs, and valid permissions', () => {
    const items = menuSections.flatMap((section) => section.items)
    expect(items).toHaveLength(9)

    const keys = items.map((item) => item.key)
    const urls = items.map((item) => item.url)
    expect(keys.every((key) => typeof key === 'string' && key.length > 0)).toBe(
      true,
    )
    expect(new Set(keys).size).toBe(items.length)
    expect(new Set(urls).size).toBe(items.length)

    for (const item of items) {
      expect(item.requiredPermission).toBeDefined()
      expect(VALID_MENU_PERMISSIONS.has(item.requiredPermission ?? '')).toBe(
        true,
      )
    }
  })

  it('keeps every section label and menu title concise and at most 26 characters', () => {
    for (const label of menuSections.flatMap((section) => [
      section.label,
      ...section.items.flatMap((item) => [
        item.title,
        ...(item.items ?? []).map((sub) => sub.title),
      ]),
    ])) {
      expect(label.trim().length).toBeGreaterThan(0)
      expect(label.length, `${label} exceeds 26 chars`).toBeLessThanOrEqual(26)
    }
  })

  it('shows all 9 menus when full read and settings permissions are granted', () => {
    expect(visibleUrls(ALL_COUNSELING_READ_PERMISSIONS)).toEqual([
      '/',
      '/students',
      '/incidents',
      '/cases',
      '/gate-passes',
      '/letters',
      '/activities',
      '/ethics',
      '/letter-settings',
    ])
  })

  it('hides letter-settings for read-only staff and hides all items without permissions', () => {
    const readOnlyUrls = visibleUrls(READ_ONLY_STAFF_PERMISSIONS)
    expect(readOnlyUrls).toHaveLength(8)
    expect(readOnlyUrls).not.toContain('/letter-settings')
    expect(visibleUrls([])).toEqual([])
  })
})
