import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { HomeroomStudentRow, PredicateLetter } from '../types'
import { homeroomIdentityColumns } from './homeroomTableColumns'

export type HomeroomConductField =
  'worshipConduct' | 'moralConduct' | 'diligence'

export const CONDUCT_NONE = 'none'

export const CONDUCT_PREDICATES: { value: PredicateLetter; label: string }[] = [
  { value: 'A', label: 'Sangat baik' },
  { value: 'B', label: 'Baik' },
  { value: 'C', label: 'Cukup' },
  { value: 'D', label: 'Perlu bimbingan' },
]

export function parseConductPredicate(
  raw: AcceptableValue,
): PredicateLetter | null {
  if (raw === 'A' || raw === 'B' || raw === 'C' || raw === 'D') return raw
  return null
}

export function createHomeroomConductColumns(options: {
  canEdit: () => boolean
  readValue: (
    row: HomeroomStudentRow,
    field: HomeroomConductField,
  ) => PredicateLetter | null
  onUpdate: (
    row: HomeroomStudentRow,
    field: HomeroomConductField,
    value: PredicateLetter | null,
  ) => void
}): DataTableColumnDef<HomeroomStudentRow>[] {
  function conductCol(
    field: HomeroomConductField,
    header: string,
  ): DataTableColumnDef<HomeroomStudentRow> {
    return {
      id: field,
      header,
      size: 120,
      enableSorting: false,
      meta: { align: 'center', mobileLabel: header },
      cell: ({ row }) =>
        h(
          Select,
          {
            modelValue: options.readValue(row.original, field) ?? CONDUCT_NONE,
            disabled: !options.canEdit(),
            'onUpdate:modelValue': (val: AcceptableValue) =>
              options.onUpdate(row.original, field, parseConductPredicate(val)),
          },
          () => [
            h(
              SelectTrigger,
              {
                class: 'mx-auto w-28',
                'aria-label': `${header} ${row.original.studentName ?? ''}`,
              },
              () => h(SelectValue),
            ),
            h(SelectContent, null, () => [
              h(SelectItem, { value: CONDUCT_NONE }, () => 'Belum dinilai'),
              ...CONDUCT_PREDICATES.map((predicate) =>
                h(
                  SelectItem,
                  { value: predicate.value },
                  () => predicate.label,
                ),
              ),
            ]),
          ],
        ),
    }
  }

  return [
    ...homeroomIdentityColumns(),
    conductCol('worshipConduct', 'Ibadah'),
    conductCol('moralConduct', 'Akhlak'),
    conductCol('diligence', 'Kerajinan'),
  ]
}
