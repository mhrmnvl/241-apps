<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { EVENT_STATUSES, eventStatusLabel } from '@/features/exam-event/types'
import { AcademicPeriodFilter } from '@/features/lookup/semester'

defineProps<{
  semesterId: string
  status: string
}>()

const emit = defineEmits<{
  'update:semesterId': [value: string]
  'update:status': [value: string]
}>()

const statusFieldId = useId()
</script>

<template>
  <AcademicPeriodFilter
    :semester-id="semesterId"
    @update:semester-id="emit('update:semesterId', $event)"
  />
  <FloatingLabelField
    label="Status"
    :for="statusFieldId"
    class="w-fit min-w-32"
    floating
  >
    <Select
      :model-value="status"
      @update:model-value="emit('update:status', String($event ?? 'ALL'))"
    >
      <SelectTrigger
        :id="statusFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="option in EVENT_STATUSES"
          :key="option"
          :value="option"
        >
          {{ eventStatusLabel(option) }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
