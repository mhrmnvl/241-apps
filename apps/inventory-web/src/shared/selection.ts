import { computed, shallowRef } from 'vue'
import type { ComputedRef, ShallowRef } from 'vue'

export interface PersistentSelection<T extends { id: string }> {
  selectedMap: ShallowRef<Map<string, T>>
  selectedItems: ComputedRef<T[]>
  selectedCount: ComputedRef<number>
  isSelected: (id: string) => boolean
  toggleOne: (row: T, checked: boolean) => void
  toggleAll: (visibleRows: readonly T[], checked: boolean) => void
  clear: () => void
}

export function usePersistentSelection<
  T extends { id: string },
>(): PersistentSelection<T> {
  const selectedMap = shallowRef<Map<string, T>>(new Map())

  const selectedItems = computed<T[]>(() =>
    Array.from(selectedMap.value.values()),
  )
  const selectedCount = computed<number>(() => selectedMap.value.size)

  function isSelected(id: string): boolean {
    return selectedMap.value.has(id)
  }

  function toggleOne(row: T, checked: boolean): void {
    const next = new Map(selectedMap.value)
    if (checked) {
      next.set(row.id, row)
    } else {
      next.delete(row.id)
    }
    selectedMap.value = next
  }

  function toggleAll(visibleRows: readonly T[], checked: boolean): void {
    if (visibleRows.length === 0) return
    const next = new Map(selectedMap.value)
    for (const row of visibleRows) {
      if (checked) {
        next.set(row.id, row)
      } else {
        next.delete(row.id)
      }
    }
    selectedMap.value = next
  }

  function clear(): void {
    if (selectedMap.value.size === 0) return
    selectedMap.value = new Map()
  }

  return {
    selectedMap,
    selectedItems,
    selectedCount,
    isSelected,
    toggleOne,
    toggleAll,
    clear,
  }
}
