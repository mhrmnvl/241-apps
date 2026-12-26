<script setup lang="ts">
import { Loader2, Pencil, Save } from '@lucide/vue'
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
import type { PredicateWord } from '../types'

const props = defineProps<{
  title: string
  words: PredicateWord[]
  editing: boolean
  saving: boolean
}>()

const emit = defineEmits<{
  startEdit: []
  cancelEdit: []
  save: []
}>()

const WORD_COLUMNS: DataTableColumnDef<PredicateWord>[] = [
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
      mobileValue: (row: PredicateWord) => row.label || '-',
    },
    cell: ({ row }) => row.original.label || '-',
  },
]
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
      <div
        v-if="editing"
        class="grid gap-3 md:grid-cols-2"
      >
        <FloatingLabelField
          v-for="word in props.words"
          :key="word.letter"
          :label="`Predikat ${word.letter}`"
          floating
        >
          <Input
            v-model="word.label"
            maxlength="60"
          />
        </FloatingLabelField>
      </div>

      <DataTable
        v-else
        mobile="cards"
        :columns="WORD_COLUMNS"
        :data="words"
        hide-per-page
        hide-pagination
      />
    </CardContent>
  </Card>
</template>
