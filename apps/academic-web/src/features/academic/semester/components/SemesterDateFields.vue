<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'

defineProps<{
  startDate: string
  submitting: boolean
}>()
</script>

<template>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="startDate"
      label="Tanggal Mulai"
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          placeholder="Pilih tanggal mulai"
          :allow-future-dates="true"
          :disabled="submitting"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="endDate"
      label="Tanggal Selesai"
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          placeholder="Pilih tanggal selesai"
          :allow-future-dates="true"
          :min-date="startDate || undefined"
          :disabled="submitting"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
