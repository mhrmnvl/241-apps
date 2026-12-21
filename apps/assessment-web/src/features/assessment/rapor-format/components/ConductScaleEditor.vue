<script setup lang="ts">
import { Loader2, Pencil, Plus, Save, Trash2 } from '@lucide/vue'
import { DataTable, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { PredicateLetter, ScaleBand } from '../types'

const props = defineProps<{
  title: string
  bands: ScaleBand[]
  editing: boolean
  saving: boolean
}>()

const emit = defineEmits<{
  startEdit: []
  cancelEdit: []
  save: []
  addBand: []
  removeBand: [index: number]
}>()

const LETTERS: PredicateLetter[] = ['A', 'B', 'C', 'D']

const SCALE_COLUMNS: DataTableColumnDef<ScaleBand>[] = [
  {
    accessorKey: 'minScore',
    header: 'Minimum',
    meta: { align: 'center', mobileLabel: 'Minimum' },
  },
  {
    accessorKey: 'letter',
    header: 'Huruf',
    meta: { align: 'center', mobileLabel: 'Huruf' },
  },
  {
    accessorKey: 'label',
    header: 'Predikat',
    meta: {
      align: 'left',
      mobileLabel: 'Predikat',
      mobileValue: (row: ScaleBand) => row.label || '-',
    },
    cell: ({ row }) => row.original.label || '-',
  },
]

function updateLetter(band: ScaleBand, value: AcceptableValue) {
  if (value === 'A' || value === 'B' || value === 'C' || value === 'D') {
    band.letter = value
  }
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">{{ title }}</CardTitle>
      <div
        v-if="editing"
        class="flex items-center gap-2"
      >
        <Button
          variant="outline"
          :disabled="saving"
          @click="emit('cancelEdit')"
        >
          Batal
        </Button>
        <Button
          :disabled="saving"
          @click="emit('save')"
        >
          <Loader2
            v-if="saving"
            class="animate-spin"
          />
          <Save v-else />
          {{ saving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </div>
      <Button
        v-else
        variant="outline"
        @click="emit('startEdit')"
      >
        <Pencil />
        Ubah
      </Button>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-4"
    >
      <template v-if="editing">
        <div
          v-for="(band, index) in props.bands"
          :key="index"
          class="grid gap-2 md:grid-cols-[9rem_8rem_1fr_auto] md:items-end"
        >
          <FloatingLabelField
            label="Minimum"
            floating
          >
            <Input
              v-model.number="band.minScore"
              type="number"
              min="0"
              max="100"
            />
          </FloatingLabelField>
          <FloatingLabelField
            label="Huruf"
            floating
          >
            <Select
              :model-value="band.letter"
              @update:model-value="(v) => updateLetter(band, v)"
            >
              <SelectTrigger class="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="letter in LETTERS"
                  :key="letter"
                  :value="letter"
                >
                  {{ letter }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
          <FloatingLabelField
            label="Predikat"
            floating
          >
            <Input
              v-model="band.label"
              maxlength="60"
            />
          </FloatingLabelField>
          <Button
            variant="outline"
            @click="emit('removeBand', index)"
          >
            <Trash2 />
            Hapus
          </Button>
        </div>
        <div class="flex justify-end">
          <Button
            variant="outline"
            @click="emit('addBand')"
          >
            <Plus />
            Tambah Predikat
          </Button>
        </div>
      </template>

      <DataTable
        v-else
        mobile="cards"
        :columns="SCALE_COLUMNS"
        :data="bands"
        hide-per-page
        hide-pagination
      />
    </CardContent>
  </Card>
</template>
