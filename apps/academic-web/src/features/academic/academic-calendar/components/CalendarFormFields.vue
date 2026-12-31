<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { CalendarRange, CalendarTypeRef } from '../types'

defineProps<{
  selectableTypes: CalendarTypeRef[]
  canReadCalendarTypes: boolean
  canReadAcademicYears: boolean
  isEditMode: boolean
  disabled: boolean
  dateRangeValue: CalendarRange
  dateRangeError?: string
  submitError?: string | null
  isPublic: boolean
}>()

const emit = defineEmits<{
  'update:date-range': [value: CalendarRange]
  'update:is-public': [value: boolean]
}>()
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="!canReadCalendarTypes"
      role="status"
      data-testid="calendar-type-permission-notice"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Daftar kategori agenda tidak dapat dimuat karena akun Anda tidak
        memiliki izin membaca tipe kalender. Hubungi administrator untuk
        mengakses pilihan kategori agenda.
      </AlertDescription>
    </Alert>

    <Alert
      v-if="!isEditMode && !canReadAcademicYears"
      role="status"
      data-testid="academic-year-permission-notice"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Tahun ajaran aktif tidak dapat dimuat karena akun Anda tidak memiliki
        izin membaca tahun ajaran.
      </AlertDescription>
    </Alert>

    <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
      <FloatingField
        v-slot="{ componentField }"
        name="title"
        label="Nama Agenda"
        required
        class="md:col-span-2"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="200"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="typeId"
        label="Kategori Agenda"
        required
      >
        <Select
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled || selectableTypes.length === 0"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih Kategori" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="calendarType in selectableTypes"
              :key="calendarType.id"
              :value="calendarType.id"
            >
              {{ calendarType.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <FloatingLabelField
        label="Rentang Tanggal"
        required
        :floating="Boolean(dateRangeValue.start || dateRangeValue.end)"
        :error="dateRangeError"
      >
        <DateRangePicker
          :model-value="dateRangeValue"
          placeholder="Pilih rentang tanggal"
          :disabled="disabled"
          :aria-invalid="Boolean(dateRangeError)"
          @update:model-value="emit('update:date-range', $event)"
        />
      </FloatingLabelField>

      <FloatingField
        v-slot="{ componentField }"
        name="startTime"
        label="Jam Mulai (Opsional)"
        always-float
      >
        <FormControl>
          <Input
            v-bind="componentField"
            type="time"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="endTime"
        label="Jam Selesai (Opsional)"
        always-float
      >
        <FormControl>
          <Input
            v-bind="componentField"
            type="time"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="description"
        label="Deskripsi / Keterangan (Opsional)"
        class="md:col-span-2"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            :disabled="disabled"
            class="min-h-[120px] resize-none"
          />
        </FormControl>
      </FloatingField>

      <div class="flex items-start gap-3 rounded-md border p-3 md:col-span-2">
        <Switch
          id="calendar-is-public"
          :model-value="isPublic"
          :disabled="disabled"
          aria-describedby="calendar-is-public-hint"
          @update:model-value="emit('update:is-public', $event)"
        />
        <div class="space-y-0.5">
          <Label for="calendar-is-public">Tampilkan di situs madrasah</Label>
          <p
            id="calendar-is-public-hint"
            class="text-xs text-muted-foreground"
          >
            Kalau menyala, semua orang di internet dapat membaca nama, kategori,
            tanggal, dan jam agenda ini. Keterangan dan kelasnya tidak ikut
            tampil.
          </p>
        </div>
      </div>
    </div>

    <Alert
      v-if="submitError"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ submitError }}</AlertDescription>
    </Alert>
  </div>
</template>
