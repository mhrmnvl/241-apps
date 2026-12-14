<script setup lang="ts">
import { AlertTriangle, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import type { EditableTimeSlotRow } from '../composables/useTimeSlotManager'
import { durationBetween } from '../domain/time-of-day'
import type { TimeSlotType } from '../types'

const props = defineProps<{
  row: EditableTimeSlotRow
  types: TimeSlotType[]
  gapLabel: string | null
  canEdit: boolean
  canDelete: boolean
}>()

const emit = defineEmits<{
  updateOrder: [value: number]
  updateName: [value: string]
  changeStart: [value: string]
  updateEnd: [value: string]
  changeType: [typeId: string]
  requestDelete: []
}>()

function lengthLabel(): string {
  const minutes = durationBetween(props.row.startTime, props.row.endTime)
  return minutes === null ? '-' : `${minutes} menit`
}

function handleTypeChange(value: AcceptableValue) {
  if (typeof value === 'string') emit('changeType', value)
}
</script>

<template>
  <TableRow>
    <TableCell class="px-3 py-2 text-center align-middle">
      <Input
        :model-value="row.order"
        type="number"
        min="1"
        class="mx-auto w-16 text-center"
        :disabled="!canEdit || row.saving"
        @update:model-value="(val) => emit('updateOrder', Number(val))"
      />
    </TableCell>
    <TableCell class="px-3 py-2 align-middle">
      <Input
        :model-value="row.name"
        placeholder="cth: Jam ke-1"
        class="text-center"
        :disabled="!canEdit || row.saving"
        @update:model-value="(val) => emit('updateName', String(val))"
      />
    </TableCell>
    <TableCell class="px-3 py-2 align-middle">
      <Input
        :model-value="row.startTime"
        type="time"
        class="text-center"
        :disabled="!canEdit || row.saving"
        @update:model-value="(val) => emit('changeStart', String(val))"
      />
      <p
        v-if="gapLabel"
        class="mt-1 flex items-center justify-center gap-1 text-xs text-muted-foreground"
      >
        <AlertTriangle class="size-3 shrink-0" />
        {{ gapLabel }}
      </p>
    </TableCell>
    <TableCell class="px-3 py-2 align-middle">
      <Input
        :model-value="row.endTime"
        type="time"
        class="text-center"
        :disabled="!canEdit || row.saving"
        @update:model-value="(val) => emit('updateEnd', String(val))"
      />
    </TableCell>
    <TableCell
      class="px-3 py-2 text-center align-middle text-sm text-muted-foreground"
    >
      {{ lengthLabel() }}
    </TableCell>
    <TableCell class="px-3 py-2 align-middle">
      <Select
        :model-value="row.typeId"
        :disabled="!canEdit || row.saving"
        @update:model-value="handleTypeChange"
      >
        <SelectTrigger class="w-full justify-center">
          <SelectValue placeholder="Pilih tipe..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="type in types"
            :key="type.id"
            :value="type.id"
          >
            {{ type.name }} · {{ type.defaultDurationMinutes }} menit
          </SelectItem>
        </SelectContent>
      </Select>
    </TableCell>
    <TableCell
      v-if="canEdit || canDelete"
      class="px-3 py-2 text-center align-middle"
    >
      <div class="flex items-center justify-center">
        <Button
          v-if="canDelete || row.id === null"
          type="button"
          size="icon"
          variant="ghost"
          class="text-destructive hover:bg-destructive/10 hover:text-destructive"
          aria-label="Hapus jam pelajaran"
          :disabled="row.saving"
          @click="emit('requestDelete')"
        >
          <Trash2 class="size-4" />
        </Button>
      </div>
    </TableCell>
  </TableRow>
</template>
