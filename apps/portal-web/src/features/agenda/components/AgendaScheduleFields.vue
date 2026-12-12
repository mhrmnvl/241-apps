<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { useDateTimeParts } from '@/shared/composables/useDateTimeParts'

const startTime = defineModel<string>('startTime', { required: true })
const endTime = defineModel<string>('endTime', { required: true })

defineProps<{
  startError?: string
  endError?: string
}>()

const { date: startDate, time: startTimeVal } = useDateTimeParts(
  () => startTime.value,
  (next) => {
    startTime.value = next
  },
  '08:00',
)

const { date: endDate, time: endTimeVal } = useDateTimeParts(
  () => endTime.value,
  (next) => {
    endTime.value = next
  },
  '12:00',
)
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <div class="space-y-3 rounded-md border p-3">
      <p class="text-sm font-medium">Waktu Mulai (WIB)</p>
      <div class="space-y-1.5">
        <Label>Tanggal mulai</Label>
        <DatePicker
          v-model="startDate"
          placeholder="Pilih tanggal mulai"
        />
      </div>
      <div class="space-y-1.5">
        <Label for="agenda-start-time">Jam mulai</Label>
        <Input
          id="agenda-start-time"
          v-model="startTimeVal"
          type="time"
          :disabled="!startDate"
        />
      </div>
      <p
        v-if="startError"
        class="text-xs text-destructive"
      >
        {{ startError }}
      </p>
    </div>

    <div class="space-y-3 rounded-md border p-3">
      <p class="text-sm font-medium">Waktu Selesai (WIB)</p>
      <div class="space-y-1.5">
        <Label>Tanggal selesai</Label>
        <DatePicker
          v-model="endDate"
          placeholder="Pilih tanggal selesai"
        />
      </div>
      <div class="space-y-1.5">
        <Label for="agenda-end-time">Jam selesai</Label>
        <Input
          id="agenda-end-time"
          v-model="endTimeVal"
          type="time"
          :disabled="!endDate"
        />
      </div>
      <p
        v-if="endError"
        class="text-xs text-destructive"
      >
        {{ endError }}
      </p>
    </div>
  </div>
</template>
