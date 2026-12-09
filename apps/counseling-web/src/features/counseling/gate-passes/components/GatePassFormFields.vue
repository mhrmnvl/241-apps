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
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_REASON_LABELS,
} from '@/shared/labels'
import type { GatePassDirection, GatePassReasonCategory } from '../types'

defineProps<{
  isEditing: boolean
  canChangeDirection: boolean
  direction: GatePassDirection
  studentLabel?: string
  disabled?: boolean
}>()

const directionOptions: readonly GatePassDirection[] = [
  'EXIT_RETURN',
  'EXIT_EARLY',
]

const reasonCategoryOptions: readonly GatePassReasonCategory[] = [
  'ILLNESS',
  'FAMILY',
  'COMPETITION',
  'SCHOOL_DUTY',
  'OTHER',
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
      name="passDate"
      label="Tanggal Izin"
      always-float
      required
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

    <FloatingField
      v-slot="{ value, handleChange }"
      name="direction"
      label="Jenis Izin"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled || !canChangeDirection"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih jenis izin" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in directionOptions"
            :key="opt"
            :value="opt"
          >
            {{ GATE_PASS_DIRECTION_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="reasonCategory"
      label="Kategori Alasan"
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
            <SelectValue placeholder="Pilih kategori" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in reasonCategoryOptions"
            :key="opt"
            :value="opt"
          >
            {{ GATE_PASS_REASON_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="departureTime"
      label="Jam Keluar"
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
      v-if="direction === 'EXIT_RETURN'"
      v-slot="{ value, handleChange }"
      name="expectedReturnTime"
      label="Perkiraan Jam Kembali"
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
      v-slot="{ componentField }"
      name="pickupPersonName"
      label="Nama Penjemput"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="150"
          placeholder="Contoh: Bapak Hasyim"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="pickupPersonRelation"
      label="Hubungan Penjemput"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="60"
          placeholder="Contoh: Ayah / Wali"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="reason"
    label="Alasan Izin"
    required
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        placeholder="Jelaskan keperluan keluar atau pulang awal santri..."
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="notes"
    label="Catatan Tambahan"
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
