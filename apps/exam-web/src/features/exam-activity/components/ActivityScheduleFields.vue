<script setup lang="ts">
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Switch } from '@mts241alikhlash/ui/switch'
import { ACTIVITY_TOKEN_MODES } from '../types'

defineProps<{
  isOffline: boolean
  isExamType: boolean
  autoStatus: boolean
  presetTimings: {
    autoOpenLeadMinutes: number
    autoCloseGraceMinutes: number
    lateToleranceMinutes: number
    fallback: boolean
  } | null
}>()

const emit = defineEmits<{
  'update:autoStatus': [value: boolean]
}>()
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

  <FloatingLabelField
    v-if="isOffline"
    label="Jenis token"
    for="activity-token-offline"
    floating
  >
    <Input
      id="activity-token-offline"
      model-value="Token tetap"
      disabled
    />
  </FloatingLabelField>
  <FloatingLabelField
    v-else-if="isExamType"
    label="Jenis token"
    for="activity-token-fixed"
    floating
  >
    <Input
      id="activity-token-fixed"
      model-value="Token berputar"
      disabled
    />
  </FloatingLabelField>
  <FloatingField
    v-else
    v-slot="{ value, handleChange }"
    name="tokenMode"
    label="Jenis token"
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
            v-for="mode in ACTIVITY_TOKEN_MODES"
            :key="mode"
            :value="mode"
          >
            {{ mode === 'ROTATING' ? 'Token berputar' : 'Token tetap' }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </FloatingField>

  <div class="grid gap-2 sm:col-span-2">
    <label class="flex items-center gap-2 text-control">
      <Switch
        :model-value="autoStatus"
        aria-label="Auto status"
        @update:model-value="emit('update:autoStatus', Boolean($event))"
      />
      <span>Auto status</span>
    </label>
    <p
      v-if="presetTimings"
      class="text-control text-muted-foreground"
    >
      Status berubah sendiri: kegiatan dibuka
      {{ presetTimings.autoOpenLeadMinutes }} menit sebelum mulai dan ditutup
      {{ presetTimings.autoCloseGraceMinutes }} menit setelah selesai. Toleransi
      terlambat {{ presetTimings.lateToleranceMinutes }} menit.
      {{
        presetTimings.fallback
          ? 'Angka ini nilai bawaan karena preset jenis ini belum tersimpan.'
          : 'Angka ini diambil dari preset kebijakan jenis yang dipilih dan bisa diubah di kebijakan kegiatan.'
      }}
    </p>
    <p
      v-else
      class="text-control text-muted-foreground"
    >
      Status berubah sendiri mengikuti preset kebijakan jenis yang dipilih.
      Angkanya tampil di halaman detail kegiatan setelah kegiatan dibuat.
    </p>
  </div>
</template>
