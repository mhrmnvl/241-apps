<script setup lang="ts">
import { useId } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  EVENT_STATUSES,
  eventStatusLabel,
  type ExamEvent,
} from '@/features/exam-event/types'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import { DRILL_ALL } from '../composables/roomDrilldownHelpers'

defineProps<{
  open: boolean
  semesterId: string
  eventStatusFilter: typeof DRILL_ALL | ExamEvent['status']
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:semesterId': [value: string]
  'update:eventStatusFilter': [value: typeof DRILL_ALL | ExamEvent['status']]
}>()

const fieldId = useId()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Periode</DialogTitle>
        <DialogDescription>Filter daftar periode ujian</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <AcademicPeriodFilter
          :model-value="semesterId"
          @update:model-value="emit('update:semesterId', $event)"
        />
        <FloatingLabelField
          label="Status"
          :for="`${fieldId}-event-status`"
          floating
        >
          <Select
            :model-value="eventStatusFilter"
            @update:model-value="
              emit(
                'update:eventStatusFilter',
                $event as typeof DRILL_ALL | ExamEvent['status'],
              )
            "
          >
            <SelectTrigger
              :id="`${fieldId}-event-status`"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem :value="DRILL_ALL">Semua</SelectItem>
              <SelectItem
                v-for="item in EVENT_STATUSES"
                :key="item"
                :value="item"
              >
                {{ eventStatusLabel(item) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="eventStatusFilter === DRILL_ALL"
          @click="emit('update:eventStatusFilter', DRILL_ALL)"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
