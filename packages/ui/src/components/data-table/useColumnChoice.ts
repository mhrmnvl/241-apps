import { computed } from 'vue'
import { useLocalStorage } from '@vueuse/core'
import type { ColumnVisibilityState, RowData } from '@tanstack/vue-table'
import { CHOOSABLE_FROM, choiceKey } from './columnChoice'
import type { DataTableProps } from './types'

export function useColumnChoice<TData extends RowData>(
  props: DataTableProps<TData>,
  hasFooter: () => boolean,
) {
  const saved = useLocalStorage<ColumnVisibilityState | null>(
    () => choiceKey(props.columns),
    {},
    { writeDefaults: false },
  )
  const isAvailable = computed(
    () => props.columns.length >= CHOOSABLE_FROM && !hasFooter(),
  )
  const visibility = computed<ColumnVisibilityState>({
    get: () => (isAvailable.value ? (saved.value ?? {}) : {}),
    set: (value) => {
      saved.value = value
    },
  })

  function reset() {
    saved.value = null
  }

  return { isAvailable, visibility, reset }
}
