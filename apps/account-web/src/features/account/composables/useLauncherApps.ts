import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { useSsoApps } from '@mts241alikhlash/platform/auth'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import {
  LAUNCHER_DETAILS,
  LAUNCHER_GROUPS,
  LAUNCHER_LABELS,
} from '../catalog/launcherCatalog'
import type { LauncherTile } from '../types'

function groupForKey(key: string) {
  return LAUNCHER_GROUPS.find((group) => group.keys.includes(key))
}

function rankForKey(key: string): number {
  const group = groupForKey(key)
  if (!group) return Number.MAX_SAFE_INTEGER
  return LAUNCHER_GROUPS.indexOf(group) * 100 + group.keys.indexOf(key)
}

export function useLauncherApps() {
  const route = useRoute()
  const { apps, load } = useSsoApps()
  const loaded = ref(false)
  const query = useQueryState('q', queryString(''))
  const category = useQueryState('category', queryString('all'))

  const categories = computed(() => {
    const titles = apps.value.map(
      (app) => groupForKey(app.key)?.title ?? 'Lainnya',
    )
    return [...LAUNCHER_GROUPS.map((group) => group.title), 'Lainnya'].filter(
      (title) => titles.includes(title),
    )
  })

  const tiles = computed<LauncherTile[]>(() => {
    const needle = query.value.trim().toLowerCase()
    return apps.value
      .map((app) => ({
        ...app,
        label:
          app.key === 'portal'
            ? (LAUNCHER_LABELS.portal ?? app.label)
            : app.label,
        group: groupForKey(app.key)?.title ?? 'Lainnya',
      }))
      .filter(
        (app) =>
          !needle ||
          `${app.label} ${LAUNCHER_DETAILS[app.key]?.description ?? ''}`
            .toLowerCase()
            .includes(needle),
      )
      .filter((app) => category.value === 'all' || app.group === category.value)
      .sort((left, right) => rankForKey(left.key) - rankForKey(right.key))
  })

  const denied = computed(() => {
    const key = route.query.denied
    return typeof key === 'string' ? (LAUNCHER_LABELS[key] ?? key) : null
  })

  async function loadApps(): Promise<void> {
    await load()
    loaded.value = true
  }

  return {
    apps,
    loaded,
    query,
    category,
    categories,
    tiles,
    denied,
    loadApps,
  }
}
