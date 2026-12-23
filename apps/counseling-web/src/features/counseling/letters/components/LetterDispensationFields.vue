<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker, TimePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  disabled?: boolean
}>()

const today = todayWib()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
    <div class="lg:col-span-2">
      <FloatingField
        v-slot="{ componentField }"
        name="activityName"
        label="Nama Kegiatan"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="200"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="lg:col-span-2">
      <FloatingField
        v-slot="{ componentField }"
        name="roleInActivity"
        label="Peran dalam Kegiatan"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="150"
            placeholder="Contoh: Peserta Lomba / Pendamping"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="startDate"
      label="Tanggal Mulai"
      always-float
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          :min-date="today"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="endDate"
      label="Tanggal Selesai"
      always-float
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          :min-date="today"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="startTime"
      label="Jam Mulai"
      always-float
    >
      <FormControl>
        <TimePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="endTime"
      label="Jam Selesai"
      always-float
    >
      <FormControl>
        <TimePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <div class="sm:col-span-2 lg:col-span-4">
      <FloatingField
        v-slot="{ componentField }"
        name="reason"
        label="Alasan / Keperluan Dispensasi"
        required
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="2"
            maxlength="500"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>
  </div>
</template>
