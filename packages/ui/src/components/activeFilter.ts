import type { Ref } from 'vue'
import { formatDateRange } from '@mts241alikhlash/web-shared/utils/format'
import type { DateRangeValue } from './dateRangeValue'

export interface ActiveFilter {
  label: string
  text: string
  clear: () => void
}

type FilterNames =
  | Readonly<Record<string, string>>
  | readonly (
      { value: string; label: string } | { id: string; name?: string | null }
    )[]
  | ((value: string) => string)

function nameOf(names: FilterNames, value: string): string {
  if (typeof names === 'function') return names(value)
  if (!isList(names)) return names[value] ?? ''
  for (const item of names) {
    if ('id' in item) {
      if (item.id === value) return item.name ?? ''
    } else if (item.value === value) return item.label
  }
  return ''
}

function isList(
  names: FilterNames,
): names is Extract<FilterNames, readonly unknown[]> {
  return Array.isArray(names)
}

export function activeFilter<T extends string | number>(
  label: string,
  model: Ref<T>,
  names: FilterNames,
  empty: NoInfer<T> | 'ALL' = 'ALL',
): ActiveFilter[] {
  if (model.value === empty) return []
  return [
    {
      label,
      text: nameOf(names, String(model.value)),
      clear: () => {
        model.value = empty as T
      },
    },
  ]
}

export function activeDateRange(
  label: string,
  model: Ref<DateRangeValue>,
): ActiveFilter[] {
  const { start, end } = model.value
  if (!start && !end) return []
  return [
    {
      label,
      text: formatDateRange(start, end),
      clear: () => {
        model.value = { start: '', end: '' }
      },
    },
  ]
}
