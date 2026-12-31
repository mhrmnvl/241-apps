import type { ExternalSelectColumnOptions } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'

export function useSelectedRows<T extends { id: string }>(
  rows: () => T[],
  label: string,
) {
  const selectedIds = ref(new Set<string>())
  const selectedCount = computed(() => selectedIds.value.size)

  watch(rows, (visible) => {
    if (!selectedIds.value.size) return
    const valid = new Set(visible.map(({ id }) => id))
    for (const id of selectedIds.value) {
      if (!valid.has(id)) selectedIds.value.delete(id)
    }
  })

  const selection: ExternalSelectColumnOptions<T> = {
    rows,
    isSelected: (id) => selectedIds.value.has(id),
    toggleOne(row, checked) {
      if (checked) selectedIds.value.add(row.id)
      else selectedIds.value.delete(row.id)
    },
    toggleAllVisible(checked) {
      if (checked) selectedIds.value = new Set(rows().map(({ id }) => id))
      else selectedIds.value.clear()
    },
    ariaLabelAll: `Pilih semua ${label}`,
    ariaLabelRow: `Pilih ${label}`,
  }

  return {
    selectedIds,
    selectedCount,
    selection,
    clearSelection: () => selectedIds.value.clear(),
  }
}
