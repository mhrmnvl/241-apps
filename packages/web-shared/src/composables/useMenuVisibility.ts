import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import type { MenuItem, MenuSection, SubMenuItem } from '../types/menu.types'

interface PermissionGate {
  requiredPermission?: string
  requiredAnyPermission?: string[]
}

export function useMenuVisibility(
  menuSections: MaybeRefOrGetter<MenuSection[]>,
  permissions: MaybeRefOrGetter<string[]>,
) {
  function isAllowed(gate: PermissionGate): boolean {
    const held = toValue(permissions)
    if (gate.requiredPermission) return held.includes(gate.requiredPermission)
    if (gate.requiredAnyPermission?.length)
      return gate.requiredAnyPermission.some((code) => held.includes(code))
    return true
  }

  function visibleItems<T extends MenuItem | SubMenuItem>(items: T[]): T[] {
    return items.filter(isAllowed).flatMap((item) => {
      if (!item.items?.length) return [item]
      const nested = visibleItems(item.items)
      return nested.length ? [{ ...item, items: nested }] : []
    })
  }

  const filteredSections = computed(() =>
    toValue(menuSections)
      .filter(isAllowed)
      .map((section) => ({ ...section, items: visibleItems(section.items) }))
      .filter((section) => section.items.length > 0),
  )

  return { filteredSections }
}
