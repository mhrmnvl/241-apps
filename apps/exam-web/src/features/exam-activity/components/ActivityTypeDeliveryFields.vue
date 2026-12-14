<script setup lang="ts">
import { AppCombobox, FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { examTypeLabel, type ExamType } from '@/features/exam-shared/examType'
import {
  DELIVERY_MODES,
  DELIVERY_MODE_LABELS,
  OFFLINE_KINDS,
  OFFLINE_KIND_LABELS,
  type PresetName,
} from '../types'

defineProps<{
  isExamType: boolean
  isOffline: boolean
  fixedEventLocked: boolean
  availableTypes: ExamType[]
  periodOptions: { value: string; label: string }[]
}>()

const nonExamPresetTypes: readonly PresetName[] = ['DAILY', 'ASSIGNMENT']
</script>

<template>
  <FloatingField
    v-if="isExamType"
    v-slot="{ value, handleChange }"
    name="eventId"
    label="Periode ujian"
    required
  >
    <div class="content-start">
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="periodOptions"
          :disabled="fixedEventLocked"
          placeholder="Pilih periode ujian"
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="type"
    label="Jenis"
    required
  >
    <div class="content-start">
      <Select
        :model-value="typeof value === 'string' ? value : undefined"
        :disabled="fixedEventLocked"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="option in availableTypes"
            :key="option"
            :value="option"
          >
            {{ examTypeLabel(option) }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>

  <FloatingField
    v-if="!isExamType"
    v-slot="{ value, handleChange }"
    name="presetName"
    label="Preset kebijakan"
    required
  >
    <div class="content-start">
      <Select
        :model-value="typeof value === 'string' ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="name in nonExamPresetTypes"
            :key="name"
            :value="name"
          >
            {{ examTypeLabel(name) }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="deliveryMode"
    label="Delivery"
    required
  >
    <div class="content-start">
      <Select
        :model-value="typeof value === 'string' ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="mode in DELIVERY_MODES"
            :key="mode"
            :value="mode"
          >
            {{ DELIVERY_MODE_LABELS[mode] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>

  <FloatingField
    v-if="isOffline"
    v-slot="{ value, handleChange }"
    name="offlineKind"
    label="Type"
    required
  >
    <div class="content-start">
      <Select
        :model-value="typeof value === 'string' && value ? value : undefined"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full"><SelectValue /></SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="kind in OFFLINE_KINDS"
            :key="kind"
            :value="kind"
          >
            {{ OFFLINE_KIND_LABELS[kind] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>

  <FloatingField
    v-if="isOffline"
    v-slot="{ value, handleChange }"
    name="maxScore"
    label="Max score"
    required
  >
    <div class="content-start">
      <FormControl>
        <FormattedNumberInput
          :model-value="typeof value === 'number' ? value : null"
          numeric
          :max-digits="4"
          @update:model-value="handleChange"
        />
      </FormControl>
    </div>
  </FloatingField>
</template>
