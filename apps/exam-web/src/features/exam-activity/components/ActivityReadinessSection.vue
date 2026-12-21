<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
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
      <Input
        :id="fieldId"
        :model-value="date"
        type="date"
        @update:model-value="emit('update:date', String($event ?? ''))"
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
