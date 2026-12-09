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
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { EmployeeRef } from '@/features/counseling/references/types'
import { SESSION_METHOD_LABELS } from '@/shared/labels'
import type { SessionMethod } from '../types'
import SessionNoteFields from './SessionNoteFields.vue'

defineProps<{
  employees: readonly EmployeeRef[]
  disabled?: boolean
}>()

const methodOptions: readonly SessionMethod[] = [
  'INDIVIDUAL',
  'GROUP',
  'MEDIATION',
  'PARENT_CONSULTATION',
  'HOME_VISIT',
]

function onCounselorChange(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  handleChange(next === 'NONE' ? '' : next)
}
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="sessionDate"
      label="Tanggal Sesi"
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
      v-slot="{ componentField }"
      name="sessionTime"
      label="Jam Sesi (HH:mm)"
      always-float
    >
      <FormControl>
        <Input
          v-bind="componentField"
          placeholder="09:30"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="method"
      label="Metode Konseling"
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
            <SelectValue placeholder="Pilih metode" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in methodOptions"
            :key="opt"
            :value="opt"
          >
            {{ SESSION_METHOD_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="counselorUserId"
      label="Guru BK Pelaksana"
      always-float
    >
      <Select
        :model-value="typeof value === 'string' && value ? value : 'NONE'"
        :disabled="disabled"
        @update:model-value="onCounselorChange($event, handleChange)"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Otomatis akun saat ini" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="NONE">Gunakan akun saat ini</SelectItem>
          <SelectItem
            v-for="emp in employees"
            :key="emp.userId"
            :value="emp.userId"
          >
            {{ emp.fullName ?? emp.nip ?? emp.userId }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="location"
      label="Lokasi Sesi"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="nextFollowUpDate"
      label="Jadwal Tindak Lanjut"
      always-float
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          allow-future-dates
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>

  <SessionNoteFields :disabled="disabled" />
</template>
