import type { Ref } from 'vue'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'

export function reconcileFilter(
  selected: Ref<string>,
  options: FilterOption[],
  every: string,
): void {
  if (options.length === 1) {
    selected.value = options[0]?.value ?? every
    return
  }
  if (
    selected.value !== every &&
    !options.some((option) => option.value === selected.value)
  ) {
    selected.value = every
  }
}

export function reconcileRequiredFilter(
  selected: Ref<string>,
  options: FilterOption[],
): void {
  if (
    selected.value &&
    !options.some((option) => option.value === selected.value)
  ) {
    selected.value = ''
  }
  if (!selected.value && options.length > 0) {
    selected.value = options[0]?.value ?? ''
  }
}
