<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type { ReportEventOption } from '../composables/useRoomReportList'

defineProps<{
  events: ReportEventOption[]
  eventId: string
}>()

const emit = defineEmits<{
  changeEvent: [value: AcceptableValue]
}>()

const fieldId = useId()
</script>

<template>
  <FloatingLabelField
    label="Periode Ujian"
    :for="fieldId"
    class="w-fit min-w-44 max-w-64"
    floating
  >
    <Select
      :model-value="eventId"
      @update:model-value="emit('changeEvent', $event)"
    >
      <SelectTrigger
        :id="fieldId"
        class="w-full"
      >
        <SelectValue placeholder="Pilih periode" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="event in events"
          :key="event.id"
          :value="event.id"
        >
          {{ event.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
