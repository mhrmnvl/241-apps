<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'

defineProps<{
  disabled?: boolean
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
    <div class="lg:col-span-2">
      <FloatingField
        v-slot="{ componentField }"
        name="periodLabel"
        label="Periode Kehadiran"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="100"
            placeholder="Contoh: Semester Ganjil / Nov 2026"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="lg:col-span-2">
      <FloatingField
        v-slot="{ componentField }"
        name="academicYearLabel"
        label="Tahun Ajaran"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="30"
            placeholder="2026/2027"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="attendancePercent"
      label="Persentase Kehadiran"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="%"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="sickDays"
      label="Sakit (Hari)"
      always-float
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="hari"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="excusedDays"
      label="Izin (Hari)"
      always-float
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="hari"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="absentDays"
      label="Alpa (Hari)"
      always-float
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="hari"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
