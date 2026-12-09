<script setup lang="ts">
import { DatePicker, TimePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import { INCIDENT_STATUS_LABELS } from '@/shared/labels'
import type { IncidentStatus } from '../types'

defineProps<{
  isEditing: boolean
  studentLabel?: string
  disabled?: boolean
}>()

const statusOptions: readonly IncidentStatus[] = [
  'OPEN',
  'FOLLOW_UP',
  'RESOLVED',
]
</script>

<template>
  <div
    v-if="isEditing"
    class="rounded-md border bg-muted/30 px-3 py-2 text-sm"
  >
    <p class="text-xs text-muted-foreground">Santri</p>
    <p class="font-medium">{{ studentLabel || '-' }}</p>
  </div>
  <StudentPickerField
    v-else
    required
    :disabled="disabled"
  />

  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="occurredOn"
      label="Tanggal"
      always-float
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="occurredTime"
      label="Jam Datang"
      always-float
      required
    >
      <FormControl>
        <TimePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="summary"
    label="Alasan Kesiangan"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="actionTaken"
    label="Tindakan Piket"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="isEditing"
    v-slot="{ value, handleChange }"
    name="status"
    label="Status"
    always-float
    required
  >
    <Select
      :model-value="value"
      :disabled="disabled"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih status" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="opt in statusOptions"
          :key="opt"
          :value="opt"
        >
          {{ INCIDENT_STATUS_LABELS[opt] }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
</template>
