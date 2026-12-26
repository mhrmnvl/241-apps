<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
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
import type { AssessmentType } from '@/features/assessment/assessment-item'

defineProps<{
  mode: 'summative' | 'sas'
  typeOptions: { value: AssessmentType; label: string }[]
}>()
</script>

<template>
  <FloatingField
    v-if="mode === 'summative'"
    v-slot="{ value, handleChange }"
    name="type"
    label="Jenis Penilaian"
    required
  >
    <FormControl>
      <Select
        :model-value="String(value ?? 'DAILY')"
        @update:model-value="(v) => handleChange(String(v ?? 'DAILY'))"
      >
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="opt in typeOptions"
            :key="opt.value"
            :value="opt.value"
          >
            {{ opt.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="name"
    :label="mode === 'sas' ? 'Nama Penilaian ASAS' : 'Nama Tugas'"
    required
  >
    <FormControl>
      <Input
        :model-value="String(value ?? '')"
        @update:model-value="(v) => handleChange(String(v))"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="material"
    label="Ringkasan TP / Lingkup Materi"
  >
    <FormControl>
      <Textarea
        rows="3"
        maxlength="500"
        :model-value="String(value ?? '')"
        @update:model-value="(v) => handleChange(String(v))"
      />
    </FormControl>
  </FloatingField>

  <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="assessmentDate"
      label="Tanggal"
    >
      <FormControl>
        <DatePicker
          :model-value="String(value ?? '')"
          allow-future-dates
          @update:model-value="(v) => handleChange(String(v ?? ''))"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="maxScore"
      label="Skor Maksimal"
    >
      <FormControl>
        <Input
          type="number"
          min="1"
          max="100"
          :model-value="Number(value ?? 100)"
          @update:model-value="(v) => handleChange(Number(v))"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="kktp"
      label="KKTP"
    >
      <FormControl>
        <Input
          type="number"
          min="0"
          max="100"
          step="1"
          :model-value="
            value === null || value === undefined ? '' : String(value)
          "
          @update:model-value="
            (v) =>
              handleChange(
                v === '' || v === null || v === undefined ? null : Number(v),
              )
          "
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
