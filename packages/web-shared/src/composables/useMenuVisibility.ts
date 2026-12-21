import { computed, toValue } from 'vue'
import type { ComputedRef, MaybeRefOrGetter, Ref } from 'vue'
import type { MenuItem, MenuSection, SubMenuItem } from '../types/menu.types'
import { menuItemKey } from '../types/menu.types'

export interface MenuVisibilityContext {
  roles: Ref<string[]> | ComputedRef<string[]>
  permissions: Ref<string[]> | ComputedRef<string[]>
  hiddenMenuKeys?: Ref<string[]> | ComputedRef<string[]>
}

export function useMenuVisibility(
  menuSections: MaybeRefOrGetter<MenuSection[]>,
  ctx: MenuVisibilityContext,
) {
  const isSuperAdmin = computed(() => ctx.roles.value.includes('SUPER_ADMIN'))
  const hiddenKeys = computed(() => new Set(ctx.hiddenMenuKeys?.value ?? []))

  function canShowByPermission(required?: string): boolean {
    if (!required) return true
    return ctx.permissions.value.includes(required)
  }

  function canShowByAnyPermission(required?: string[]): boolean {
    if (!required || required.length === 0) return true
    return required.some((p) => ctx.permissions.value.includes(p))
  }

  function canShowByRole(allowed?: string[]): boolean {
    if (!allowed || allowed.length === 0) return true
    if (isSuperAdmin.value) return true
    return allowed.some((r) => ctx.roles.value.includes(r))
  }

  function isSectionHidden(section: MenuSection): boolean {
    if (isSuperAdmin.value || !section.key) return false
    return hiddenKeys.value.has(section.key)
  }

  function isHidden(item: { key?: string; url: string }): boolean {
    if (isSuperAdmin.value) return false
    return hiddenKeys.value.has(menuItemKey(item))
  }

  function filterSubItems(subs: SubMenuItem[]): SubMenuItem[] {
    return subs
      .filter((sub) => {
        if (isHidden(sub)) return false
        if (sub.requiredPermission)
          return canShowByPermission(sub.requiredPermission)
        if (sub.requiredAnyPermission)
          return canShowByAnyPermission(sub.requiredAnyPermission)
        if (sub.allowedRoles) return canShowByRole(sub.allowedRoles)
        return true
      })
      .map((sub): SubMenuItem | null => {
        if (!sub.items) return sub
        const nested = filterSubItems(sub.items)
        if (nested.length === 0 && sub.items.length > 0) return null
        return { ...sub, items: nested }
      })
      .filter((sub): sub is SubMenuItem => sub !== null)
  }

  const filteredSections = computed((): MenuSection[] => {
    return toValue(menuSections)
      .filter((section: MenuSection) => {
        if (isSectionHidden(section)) return false
        if (section.requiredPermission)
          return canShowByPermission(section.requiredPermission)
        if (section.requiredAnyPermission)
          return canShowByAnyPermission(section.requiredAnyPermission)
        if (section.allowedRoles) return canShowByRole(section.allowedRoles)
        return true
      })
      .map((section: MenuSection): MenuSection | null => {
        const filteredItems = section.items
          .filter((item: MenuItem) => {
            if (isHidden(item)) return false
            if (item.requiredPermission)
              return canShowByPermission(item.requiredPermission)
            if (item.requiredAnyPermission)
              return canShowByAnyPermission(item.requiredAnyPermission)
            if (item.allowedRoles) return canShowByRole(item.allowedRoles)
            return true
          })
          .map((item: MenuItem): MenuItem | null => {
            if (!item.items) return item
            const filteredSubs = filterSubItems(item.items)
            if (filteredSubs.length === 0 && item.items.length > 0) return null
            return { ...item, items: filteredSubs }
          })
          .filter((item): item is MenuItem => item !== null)

        if (filteredItems.length === 0) return null
        return { ...section, items: filteredItems }
      })
      .filter((section): section is MenuSection => section !== null)
  })

  return { filteredSections }
}
