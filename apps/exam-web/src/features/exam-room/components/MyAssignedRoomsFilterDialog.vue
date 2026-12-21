<script setup lang="ts">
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
import MyAssignedRoomsFilterFields from './MyAssignedRoomsFilterFields.vue'
import type { RoomSlotPhase } from './roomOverviewColumns'

defineProps<{
  open: boolean
  dayOptions: { key: string; label: string }[]
  roomOptions: { id: string; name: string }[]
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  reset: []
}>()

const dayFilter = defineModel<string>('dayFilter', { required: true })
const roomFilter = defineModel<string>('roomFilter', { required: true })
const statusFilter = defineModel<'ALL' | RoomSlotPhase>('statusFilter', {
  required: true,
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Ruang Tugas</DialogTitle>
        <DialogDescription>
          Pilih hari, ruangan, dan status pelaksanaan.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <MyAssignedRoomsFilterFields
          v-model:day-filter="dayFilter"
          v-model:room-filter="roomFilter"
          v-model:status-filter="statusFilter"
          :day-options="dayOptions"
          :room-options="roomOptions"
          full-width
        />
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="activeFiltersCount === 0"
          @click="emit('reset')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
