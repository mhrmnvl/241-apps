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
  ACTIVITY_STATUSES,
  activityStatusLabel,
  type ActivityStatus,
} from '../types'

defineProps<{
  open: boolean
  statusFilter: 'ALL' | ActivityStatus
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:statusFilter': [value: 'ALL' | ActivityStatus]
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
        <DialogTitle>Filter Kegiatan</DialogTitle>
        <DialogDescription
          >Filter kegiatan berdasarkan status</DialogDescription
        >
      </DialogHeader>
      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Status"
          :for="fieldId"
          floating
        >
          <Select
            :model-value="statusFilter"
            @update:model-value="
              emit(
                'update:statusFilter',
                $event === 'ALL' ? 'ALL' : ($event as ActivityStatus),
              )
            "
          >
            <SelectTrigger
              :id="fieldId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem
                v-for="status in ACTIVITY_STATUSES"
                :key="status"
                :value="status"
              >
                {{ activityStatusLabel(status) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="statusFilter === 'ALL'"
          @click="emit('update:statusFilter', 'ALL')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
