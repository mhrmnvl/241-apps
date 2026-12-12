<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { useDateTimeParts } from '@/shared/composables/useDateTimeParts'
import type { ContentStatus } from '../types'

const props = defineProps<{
  isEdit: boolean
  status: ContentStatus
  canPublish: boolean
  saving: boolean
  publishing: boolean
  busy: boolean
}>()

const scheduleEnabled = defineModel<boolean>('scheduleEnabled', {
  required: true,
})
const scheduledAt = defineModel<string>('scheduledAt', { required: true })

const emit = defineEmits<{
  saveDraft: []
  publish: []
  unpublish: []
  archive: []
}>()

const { date: scheduleDate, time: scheduleTime } = useDateTimeParts(
  () => scheduledAt.value,
  (next) => {
    scheduledAt.value = next
  },
  '08:00',
)
</script>

<template>
  <div class="space-y-4 rounded-md border p-4">
    <div
      v-if="canPublish"
      class="flex items-center justify-between"
    >
      <Label for="schedule-toggle">Jadwalkan waktu terbit</Label>
      <Switch
        id="schedule-toggle"
        v-model="scheduleEnabled"
        :disabled="busy"
      />
    </div>

    <div
      v-if="canPublish && scheduleEnabled"
      class="grid gap-3 sm:grid-cols-2"
    >
      <div class="space-y-1.5">
        <Label>Tanggal terbit</Label>
        <DatePicker
          v-model="scheduleDate"
          placeholder="Pilih tanggal terbit"
        />
      </div>
      <div class="space-y-1.5">
        <Label for="schedule-time">Jam terbit (WIB)</Label>
        <Input
          id="schedule-time"
          v-model="scheduleTime"
          type="time"
          :disabled="!scheduleDate"
        />
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <Button
        type="button"
        variant="outline"
        :disabled="busy"
        @click="emit('saveDraft')"
      >
        {{ props.saving ? 'Menyimpan…' : 'Simpan draf' }}
      </Button>

      <Button
        v-if="canPublish"
        type="button"
        :disabled="busy || (scheduleEnabled && !scheduledAt)"
        @click="emit('publish')"
      >
        {{
          props.publishing
            ? 'Menerbitkan…'
            : scheduleEnabled
              ? 'Jadwalkan terbit'
              : 'Terbitkan'
        }}
      </Button>

      <Button
        v-if="
          canPublish &&
          isEdit &&
          (status === 'PUBLISHED' || status === 'SCHEDULED')
        "
        type="button"
        variant="outline"
        :disabled="busy"
        @click="emit('unpublish')"
      >
        Tarik ke draf
      </Button>

      <Button
        v-if="canPublish && isEdit && status === 'PUBLISHED'"
        type="button"
        variant="outline"
        :disabled="busy"
        @click="emit('archive')"
      >
        Arsipkan
      </Button>
    </div>
  </div>
</template>
