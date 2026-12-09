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

const LIBRARIAN_PERMISSIONS = [
  'library-dashboards.read',
  'library-catalog.read',
  'library-catalog.manage',
  'library-loans.read',
  'library-loans.manage',
  'library-fines.read',
  'library-fines.manage',
  'library-clearance.read',
  'library-policies.read',
  'library-policies.manage',
]

const PRINCIPAL_PERMISSIONS = [
  'library-dashboards.read',
  'library-catalog.read',
  'library-loans.read',
  'library-fines.read',
  'library-clearance.read',
  'library-policies.read',
]

const STUDENT_PERMISSIONS = ['library-catalog.read', 'library-loans.read-own']

const EMPLOYEE_PERMISSIONS = ['library-catalog.read', 'library-loans.read-own']

describe('menuConfig RBAC visibility', () => {
  it('shows LIBRARIAN every staff menu without /my-library', () => {
    const urls = visibleUrls(LIBRARIAN_PERMISSIONS, ['LIBRARIAN'])
    expect(urls).toEqual([
      '/',
      '/catalog',
      '/categories',
      '/circulation',
      '/loans',
      '/fines',
      '/clearance',
      '/policies',
    ])
    expect(urls).not.toContain('/my-library')
  })

  it('shows PRINCIPAL read-only menus without manage screens', () => {
    const urls = visibleUrls(PRINCIPAL_PERMISSIONS, ['PRINCIPAL'])
    expect(urls).toEqual([
      '/',
      '/catalog',
      '/loans',
      '/fines',
      '/clearance',
      '/policies',
    ])
    expect(urls).not.toContain('/categories')
    expect(urls).not.toContain('/circulation')
  })

  it('shows STUDENT and EMPLOYEE only self-service and catalog', () => {
    expect(visibleUrls(STUDENT_PERMISSIONS, ['STUDENT'])).toEqual([
      '/my-library',
      '/catalog',
    ])
    expect(visibleUrls(EMPLOYEE_PERMISSIONS, ['EMPLOYEE'])).toEqual([
      '/my-library',
      '/catalog',
    ])
  })

  it('keeps every menu label concise and at most 26 characters', () => {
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
})
