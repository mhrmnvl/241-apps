<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker, TimePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { LetterType } from '../types'
import LetterAttendanceFields from './LetterAttendanceFields.vue'
import LetterConductFields from './LetterConductFields.vue'
import LetterDispensationFields from './LetterDispensationFields.vue'

defineProps<{
  letterType: LetterType
  commitments: readonly string[]
  commitmentsError?: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:commitments': [value: string[]]
}>()

const today = todayWib()
</script>

<template>
  <div
    v-if="letterType === 'PARENT_SUMMONS'"
    class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="meetingDate"
      label="Tanggal Pertemuan"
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
      v-slot="{ componentField }"
      name="meetingDay"
      label="Hari"
      always-float
    >
      <FormControl>
        <Input
          v-bind="componentField"
          disabled
          class="bg-muted/40"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="meetingTime"
      label="Waktu Pertemuan"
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

    <FloatingField
      v-slot="{ componentField }"
      name="meetingPlace"
      label="Tempat Pertemuan"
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

    <div class="sm:col-span-2 lg:col-span-4">
      <FloatingField
        v-slot="{ componentField }"
        name="purpose"
        label="Keperluan Pertemuan"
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

  <LetterConductFields
    v-else-if="
      letterType === 'WARNING_LETTER' || letterType === 'STATEMENT_LETTER'
    "
    :letter-type="letterType"
    :commitments="commitments"
    :commitments-error="commitmentsError"
    :disabled="disabled"
    @update:commitments="emit('update:commitments', $event)"
  />

  <LetterDispensationFields
    v-else-if="letterType === 'DISPENSATION'"
    :disabled="disabled"
  />

  <LetterAttendanceFields
    v-else-if="letterType === 'ATTENDANCE_NOTICE'"
    :disabled="disabled"
  />
</template>
