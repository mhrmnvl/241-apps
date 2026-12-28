<script setup lang="ts">
import { useId } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import ActivityReadinessPanel from './ActivityReadinessPanel.vue'

defineProps<{
  date: string
  eventId: string
  activityIds: string[]
}>()

const emit = defineEmits<{
  'update:date': [value: string]
}>()

const fieldId = useId()
</script>

<template>
  <div class="space-y-3">
    <FloatingLabelField
      label="Tanggal kesiapan"
      :for="fieldId"
      class="w-fit min-w-36"
      floating
    >
      <DatePicker
        :id="fieldId"
        :model-value="date"
        allow-future-dates
        @update:model-value="emit('update:date', $event)"
      />
    </FloatingLabelField>
    <ActivityReadinessPanel
      v-if="date !== ''"
      :event-id="eventId"
      :date="date"
      :activity-ids="activityIds"
    />
  </div>
</template>
