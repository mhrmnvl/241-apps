import { type Ref, computed, ref, watch } from 'vue'
import {
  PERMISSION_APP_LABELS,
  getPermissionOrder,
  resolveAppKey,
  resolveAppLabel,
  translateModule,
} from '../constants/permissionLabels'
import type { PermissionCatalogItem } from '../types'

export interface AppBucketOption {
  key: string
  label: string
  total: number
  selected: number
}

export function usePermissionMatrix(
  permissions: Ref<PermissionCatalogItem[]>,
  permissionIds: Ref<string[]>,
) {
  const expandedGroups = ref<Record<string, boolean>>({})
  const searchQuery = ref('')
  const selectedApp = ref<string>('ALL')

  watch(
    permissions,
    (newPerms) => {
      if (newPerms.length === 0) return
      const groups: Record<string, boolean> = {}
      for (const perm of newPerms) {
        const key = `${resolveAppLabel(perm.app)} · ${translateModule(perm.module || 'Lainnya')}`
        groups[key] = expandedGroups.value[key] ?? true
      }
      expandedGroups.value = groups
    },
    { immediate: true },
  )

  const appBuckets = computed<AppBucketOption[]>(() => {
    const counts = new Map<string, { total: number; selected: number }>()
    for (const perm of permissions.value) {
      const key = resolveAppKey(perm.app)
      const current = counts.get(key) ?? { total: 0, selected: 0 }
      current.total += 1
      if (permissionIds.value.includes(perm.id)) current.selected += 1
      counts.set(key, current)
    }
    return PERMISSION_APP_LABELS.filter((entry) => counts.has(entry.key)).map(
      (entry) => {
        const stat = counts.get(entry.key) ?? { total: 0, selected: 0 }
        return {
          key: entry.key,
          label: entry.label,
          total: stat.total,
          selected: stat.selected,
        }
      },
    )
  })

  function toggleGroup(groupKey: string) {
    expandedGroups.value[groupKey] = !expandedGroups.value[groupKey]
  }

  const filteredGroupedPermissions = computed(() => {
    const query = searchQuery.value.toLowerCase().trim()
    const groups: Record<string, PermissionCatalogItem[]> = {}

    for (const perm of permissions.value) {
      const appKey = resolveAppKey(perm.app)
      if (selectedApp.value !== 'ALL' && appKey !== selectedApp.value) continue
      const mod = perm.module || 'Lainnya'
      const translatedMod = translateModule(mod)
      const appLabel = resolveAppLabel(perm.app)
      const matchesQuery =
        !query ||
        (perm.description ?? '').toLowerCase().includes(query) ||
        perm.code.toLowerCase().includes(query) ||
        mod.toLowerCase().includes(query) ||
        translatedMod.toLowerCase().includes(query) ||
        appLabel.toLowerCase().includes(query)

      if (matchesQuery) {
        const key = `${appLabel} · ${translatedMod}`
        groups[key] ??= []
        groups[key].push(perm)
      }
    }

    for (const groupName in groups) {
      groups[groupName]?.sort(
        (a, b) => getPermissionOrder(a.code) - getPermissionOrder(b.code),
      )
    }

    const appOrder = new Map(
      PERMISSION_APP_LABELS.map((entry, index) => [entry.label, index]),
    )
    return Object.fromEntries(
      Object.entries(groups).sort(([left], [right]) => {
        const [appLeft = '', modLeft = ''] = left.split(' · ')
        const [appRight = '', modRight = ''] = right.split(' · ')
        const byApp =
          (appOrder.get(appLeft) ?? 99) - (appOrder.get(appRight) ?? 99)
        return byApp !== 0 ? byApp : modLeft.localeCompare(modRight, 'id')
      }),
    )
  })

  const totalFilteredPermissionsCount = computed(
    () => Object.values(filteredGroupedPermissions.value).flat().length,
  )

  function isAllModuleSelected(modulePerms: PermissionCatalogItem[]): boolean {
    if (modulePerms.length === 0) return false
    return modulePerms.every((p) => permissionIds.value.includes(p.id))
  }

  function isSomeModuleSelected(modulePerms: PermissionCatalogItem[]): boolean {
    const selected = modulePerms.filter((p) =>
      permissionIds.value.includes(p.id),
    )
    return selected.length > 0 && selected.length < modulePerms.length
  }

  function toggleModuleAll(
    modulePerms: PermissionCatalogItem[],
    checked: boolean | 'indeterminate',
  ) {
    const moduleIds = modulePerms.map((p) => p.id)
    permissionIds.value =
      checked === true
        ? [...new Set([...permissionIds.value, ...moduleIds])]
        : permissionIds.value.filter((id) => !moduleIds.includes(id))
  }

  function togglePermission(id: string) {
    const index = permissionIds.value.indexOf(id)
    permissionIds.value =
      index > -1
        ? permissionIds.value.filter((item) => item !== id)
        : [...permissionIds.value, id]
  }

  function selectAll() {
    if (searchQuery.value || selectedApp.value !== 'ALL') {
      const filteredIds = Object.values(filteredGroupedPermissions.value)
        .flat()
        .map((p) => p.id)
      permissionIds.value = [
        ...new Set([...permissionIds.value, ...filteredIds]),
      ]
      return
    }
    permissionIds.value = permissions.value.map((p) => p.id)
  }

  function deselectAll() {
    if (searchQuery.value || selectedApp.value !== 'ALL') {
      const filteredIds = Object.values(filteredGroupedPermissions.value)
        .flat()
        .map((p) => p.id)
      permissionIds.value = permissionIds.value.filter(
        (id) => !filteredIds.includes(id),
      )
      return
    }
    permissionIds.value = []
  }

  return {
    expandedGroups,
    searchQuery,
    selectedApp,
    appBuckets,
    filteredGroupedPermissions,
    totalFilteredPermissionsCount,
    toggleGroup,
    isAllModuleSelected,
    isSomeModuleSelected,
    toggleModuleAll,
    togglePermission,
    selectAll,
    deselectAll,
  }
}
