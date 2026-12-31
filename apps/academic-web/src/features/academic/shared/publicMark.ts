import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, h, ref, watch } from 'vue'

interface PublicMarkDefault {
  typeId: () => string
  isNewEntry: () => boolean
  isHolidayType: (typeId: string) => boolean
}

export function usePublicMark(
  setMark: (isPublic: boolean) => void,
  automatic?: PublicMarkDefault,
) {
  const isChosenByPerson = ref(false)

  if (automatic) {
    watch(automatic.typeId, (typeId) => {
      if (!automatic.isNewEntry() || isChosenByPerson.value) return
      setMark(automatic.isHolidayType(typeId))
    })
  }

  function handleMarkUpdate(isPublic: boolean) {
    isChosenByPerson.value = true
    setMark(isPublic)
  }

  return { isChosenByPerson, handleMarkUpdate }
}

export function usePublicMarkFilter(allLabel: string) {
  const markOptions = [
    { value: '', label: allLabel },
    { value: 'true', label: 'Tampil di situs' },
    { value: 'false', label: 'Tidak tampil' },
  ]
  const markFilter = useQueryState(
    'isPublic',
    queryEnum(['', 'true', 'false'], ''),
  )
  const shownMark = computed(() =>
    markFilter.value ? markFilter.value === 'true' : undefined,
  )
  return { markFilter, markOptions, shownMark }
}

export function publicMarkColumn<
  T extends { isPublic: boolean },
>(): DataTableColumnDef<T> {
  return {
    id: 'isPublic',
    accessorKey: 'isPublic',
    header: 'Di Situs',
    meta: { mobileLabel: 'Di Situs' },
    cell: ({ row }) =>
      h(
        Badge,
        { variant: row.original.isPublic ? 'success' : 'secondary' },
        () => (row.original.isPublic ? 'Tampil' : 'Tidak tampil'),
      ),
  }
}
