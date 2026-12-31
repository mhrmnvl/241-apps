<script setup lang="ts">
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import { Lock, Plus, Save } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import { slotTypeBadgeVariant, slotTypeLabel } from '../types'
import type {
  BatchScheduleLesson,
  LessonEditorSubject,
  LessonEditorTimeSlot,
  ScheduleTableRow,
} from '../types'
import LessonEditableRow from './LessonEditableRow.vue'

defineProps<{
  dayLabel: string
  tableRows: ScheduleTableRow[]
  editableRows: BatchScheduleLesson[]
  availableSlots: LessonEditorTimeSlot[]
  subjects: LessonEditorSubject[]
  canUpdate: boolean
  canAdd: boolean
  saving: boolean
}>()

const emit = defineEmits<{
  updateRow: [index: number, patch: Partial<BatchScheduleLesson>]
  removeRow: [index: number]
  addRow: []
  fillAll: []
  save: []
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="rounded-md border bg-card">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead class="w-[50px] px-4 text-center">No</TableHead>
            <TableHead class="min-w-[220px]">Jam Pelajaran</TableHead>
            <TableHead class="min-w-[220px]">Mata Pelajaran</TableHead>
            <TableHead>Guru</TableHead>
            <TableHead
              v-if="canUpdate"
              class="w-[64px] pr-4 text-right"
            >
              Aksi
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <template
            v-for="(item, idx) in tableRows"
            :key="
              item.kind === 'locked'
                ? `locked-${item.slot.id}`
                : `edit-${item.rowIndex}-${idx}`
            "
          >
            <TableRow
              v-if="item.kind === 'locked'"
              class="bg-muted/40"
            >
              <TableCell class="px-4 text-center text-muted-foreground">
                <Lock class="mx-auto size-3.5" />
              </TableCell>
              <TableCell class="px-2 py-3 text-sm text-muted-foreground">
                {{ formatEntityName(item.slot.name) }} ({{
                  formatTime(item.slot.startTime)
                }}–{{ formatTime(item.slot.endTime) }})
              </TableCell>
              <TableCell class="px-2 py-3">
                <Badge :variant="slotTypeBadgeVariant(item.slot.typeCode)">
                  {{ slotTypeLabel(item.slot.typeCode) }}
                </Badge>
              </TableCell>
              <TableCell />
              <TableCell v-if="canUpdate" />
            </TableRow>

            <LessonEditableRow
              v-else
              :row-index="item.rowIndex"
              :row="editableRows[item.rowIndex]"
              :available-slots="availableSlots"
              :subjects="subjects"
              :can-update="canUpdate"
              :saving="saving"
              @update="(patch) => emit('updateRow', item.rowIndex, patch)"
              @remove="emit('removeRow', item.rowIndex)"
            />
          </template>

          <TableRow v-if="editableRows.length === 0">
            <TableCell
              :colspan="canUpdate ? 5 : 4"
              class="h-20 text-center text-xs text-muted-foreground"
            >
              Belum ada jadwal pelajaran untuk hari {{ dayLabel }}.
            </TableCell>
          </TableRow>
        </TableBody>
      </Table>
    </div>

    <div
      v-if="canUpdate"
      class="flex flex-wrap items-center justify-between gap-3"
    >
      <div class="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="!canAdd || saving"
          @click="emit('addRow')"
        >
          <Plus class="size-4" />
          Tambah Baris
        </Button>
        <Button
          v-if="editableRows.length === 0"
          type="button"
          variant="outline"
          size="sm"
          :disabled="saving || availableSlots.length === 0"
          @click="emit('fillAll')"
        >
          Isi Semua Jam
        </Button>
      </div>

      <Button
        type="button"
        size="sm"
        :disabled="saving"
        @click="emit('save')"
      >
        <Save class="size-4" />
        {{ saving ? 'Menyimpan...' : 'Simpan Perubahan' }}
      </Button>
    </div>
  </div>
</template>
