<script setup lang="ts">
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
import { INCIDENT_STATUS_LABELS } from '@/shared/labels'
import type { IncidentStatus } from '../types'

defineProps<{
  isEditing: boolean
  disabled?: boolean
}>()

const statusOptions: readonly IncidentStatus[] = [
  'OPEN',
  'FOLLOW_UP',
  'RESOLVED',
]
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="location"
      label="Lokasi Kejadian"
      :class="isEditing ? '' : 'sm:col-span-2'"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-if="isEditing"
      v-slot="{ value, handleChange }"
      name="status"
      label="Status Penanganan"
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
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="summary"
    label="Ringkasan Pelanggaran"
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
    name="chronology"
    label="Kronologi Kejadian"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="actionTaken"
    label="Tindakan / Sanksi Awal"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
