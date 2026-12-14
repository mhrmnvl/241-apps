<script setup lang="ts">
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

withDefaults(
  defineProps<{
    lockStartDate?: boolean
  }>(),
  { lockStartDate: false },
)
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="startDate"
    label="Tanggal mulai"
    required
  >
    <div class="content-start">
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="lockStartDate"
          allow-future-dates
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="startTime"
    label="Jam mulai"
    required
    always-float
  >
    <div class="content-start">
      <FormControl>
        <Input
          v-bind="componentField"
          type="time"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="endDate"
    label="Tanggal selesai"
    required
  >
    <div class="content-start">
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="endTime"
    label="Jam selesai"
    required
    always-float
  >
    <div class="content-start">
      <FormControl>
        <Input
          v-bind="componentField"
          type="time"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="durationMinutes"
    label="Durasi"
    required
  >
    <div class="content-start">
      <FormControl>
        <FormattedNumberInput
          :model-value="typeof value === 'number' ? value : null"
          numeric
          suffix=" menit"
          :max-digits="4"
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>
</template>
