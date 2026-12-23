<script setup lang="ts">
import type { TableColumn } from '@mts241alikhlash/ui'
import { computed, h, reactive, watch } from 'vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { LETTER_TYPE_LABELS } from '@/shared/labels'
import type {
  LetterCounter,
  LetterType,
  UpdateLetterCounterInput,
} from '../types'

const props = defineProps<{
  year: number
  counters: readonly LetterCounter[]
  isLoading: boolean
  saving?: boolean
}>()

const emit = defineEmits<{
  'update:year': [year: number]
  saveCounter: [payload: UpdateLetterCounterInput]
}>()

const drafts = reactive<Record<string, string>>({})

watch(
  () => props.counters,
  (rows) => {
    for (const row of rows) {
      drafts[row.letterType] = String(row.lastNumber)
    }
  },
  { immediate: true },
)

const yearOptions = computed(() => {
  const base = props.year
  return [base - 1, base, base + 1, base + 2]
})

function parsedDraft(type: LetterType): number {
  const raw = drafts[type] ?? ''
  if (!/^\d+$/.test(raw.trim())) return -1
  return Number(raw.trim())
}

function isRowValid(row: LetterCounter): boolean {
  const nextVal = parsedDraft(row.letterType)
  return nextVal >= row.maxIssuedSequence && nextVal !== row.lastNumber
}

const columns = computed<TableColumn<LetterCounter>[]>(() => [
  {
    accessorKey: 'letterType',
    header: 'Jenis Surat',
    meta: { strong: true, mobile: 'title' },
    cell: ({ row }) => LETTER_TYPE_LABELS[row.original.letterType],
  },
  {
    accessorKey: 'code',
    header: 'Kode',
    meta: { align: 'center', mobileLabel: 'Kode' },
    cell: ({ row }) => h('span', { class: 'tabular-nums' }, row.original.code),
  },
  {
    accessorKey: 'maxIssuedSequence',
    header: 'Nomor Terbit Tertinggi',
    meta: { align: 'right', mobileLabel: 'Tertinggi Terbit' },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'tabular-nums' },
        String(row.original.maxIssuedSequence),
      ),
  },
  {
    accessorKey: 'lastNumber',
    header: 'Urutan Terakhir (Floor)',
    meta: { mobileLabel: 'Urutan Floor' },
    cell: ({ row }) =>
      h('div', { class: 'flex items-center gap-2' }, [
        h(Input, {
          type: 'number',
          min: String(row.original.maxIssuedSequence),
          class: 'w-28 tabular-nums',
          'aria-label': `Urutan floor ${LETTER_TYPE_LABELS[row.original.letterType]}`,
          modelValue: drafts[row.original.letterType] ?? '',
          disabled: props.saving,
          'onUpdate:modelValue': (val: string | number) => {
            drafts[row.original.letterType] = String(val)
          },
        }),
      ]),
  },
  {
    id: 'actions',
    header: 'Aksi',
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(
        Button,
        {
          type: 'button',
          size: 'sm',
          variant: 'outline',
          disabled: props.saving || !isRowValid(row.original),
          onClick: () =>
            emit('saveCounter', {
              letterType: row.original.letterType,
              year: row.original.year,
              lastNumber: parsedDraft(row.original.letterType),
            }),
        },
        () => 'Simpan',
      ),
  },
])
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Urutan Nomor Surat per Tahun</CardTitle>
      <div class="flex items-center gap-2">
        <span class="text-xs text-muted-foreground">Tahun Kalender</span>
        <Select
          :model-value="String(year)"
          @update:model-value="emit('update:year', Number($event))"
        >
          <SelectTrigger class="w-28">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="yr in yearOptions"
              :key="yr"
              :value="String(yr)"
            >
              {{ yr }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <p class="text-xs text-muted-foreground">
        Atur nomor urut terakhir untuk migrasi tengah tahun. Nilai tidak dapat
        lebih rendah dari nomor terbit tertinggi pada tahun tersebut.
      </p>
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="[...counters]"
        :is-loading="isLoading"
        hide-pagination
        hide-per-page
        item-label="counter surat"
      >
        <template #empty>
          <DataTableEmpty message="Data counter tahun ini tidak tersedia." />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
