import { describe, expect, it } from 'vitest'
import { Star } from '@lucide/vue'
import type { MenuSection } from '../types/menu.types'
import { useMenuVisibility } from './useMenuVisibility'

const icon = Star

const sections: MenuSection[] = [
  {
    key: 'applicant',
    label: 'Pendaftaran',
    requiredPermission: 'admissions.apply',
    items: [{ title: 'Status', url: '/registration', icon }],
  },
  {
    key: 'admin',
    label: 'Admin',
    requiredPermission: 'admissions.read',
    items: [
      { title: 'Dashboard', url: '/admin', icon },
      {
        title: 'Waves',
        url: '/admin/waves',
        icon,
        requiredPermission: 'admission-waves.read',
      },
      {
        title: 'Either',
        url: '/admin/either',
        icon,
        requiredAnyPermission: ['a.read', 'b.read'],
      },
    ],
  },
]

function visible(permissions: string[]) {
  const { filteredSections } = useMenuVisibility(sections, permissions)
  return filteredSections.value.flatMap((section) =>
    section.items.map((item) => item.url),
  )
}

describe('useMenuVisibility', () => {
  it('shows an item only when the user holds its permission', () => {
    expect(visible(['admissions.read'])).toEqual([
      '/admin',
    ])
    expect(
      visible(['admissions.read', 'admission-waves.read']),
    ).toEqual(['/admin', '/admin/waves'])
  })

  it('honors requiredAnyPermission', () => {
    expect(visible(['admissions.read', 'b.read'])).toEqual([
      '/admin',
      '/admin/either',
    ])
  })

  it('hides a section when none of its items is left', () => {
    expect(visible([])).toEqual([])
    expect(visible(['admissions.apply'])).toEqual(['/registration'])
  })
})
