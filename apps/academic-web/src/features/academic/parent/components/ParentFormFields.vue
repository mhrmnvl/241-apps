<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import {
  DatePicker,
  AppCombobox,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { INCOME_RANGE_OPTIONS } from '../types'

defineProps<{
  formError: string | null
  hidePersonal: boolean
  canReadOccupations: boolean
  occupationOptions: ComboboxOption[]
  fallbackOccupationName: string
}>()
</script>

<template>
  <Alert
    v-if="formError"
    variant="destructive"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>{{ formError }}</AlertDescription>
  </Alert>

  <Alert
    v-if="!canReadOccupations"
    role="status"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>
      Daftar pekerjaan tidak dapat dimuat karena akun Anda tidak memiliki izin
      membaca data pekerjaan.
    </AlertDescription>
  </Alert>

  <Alert
    v-if="hidePersonal"
    role="status"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>
      Data pribadi disembunyikan karena akun Anda tidak memiliki izin
      melihatnya. Isinya tidak berubah saat Anda menyimpan.
    </AlertDescription>
  </Alert>

  <FloatingField
    v-slot="{ componentField }"
    name="name"
    label="Nama Lengkap"
    required
  >
    <FormControl>
      <Input
        maxlength="100"
        v-bind="componentField"
      />
    </FormControl>
  </FloatingField>

  <template v-if="!hidePersonal">
    <FloatingField
      v-slot="{ componentField }"
      name="personal.nik"
      label="NIK"
      required
    >
      <FormControl>
        <Input
          maxlength="16"
          inputmode="numeric"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <div class="grid grid-cols-2 gap-3">
      <FloatingField
        v-slot="{ componentField }"
        name="personal.birthPlace"
        label="Tempat Lahir"
        required
      >
        <FormControl>
          <Input
            maxlength="100"
            v-bind="componentField"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="personal.birthDate"
        label="Tanggal Lahir"
        required
        always-float
      >
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          min-date="1940-01-01"
          @update:model-value="handleChange"
        />
      </FloatingField>
    </div>
  </template>

  <FloatingField
    v-if="canReadOccupations"
    v-slot="{ value, handleChange }"
    name="occupationId"
    label="Pekerjaan"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="occupationOptions"
        placeholder="Pilih Pekerjaan"
        search-placeholder="Cari pekerjaan..."
        empty-text="Pekerjaan tidak ditemukan."
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    name="occupationId"
    label="Pekerjaan"
    always-float
  >
    <FormControl>
      <Input
        :model-value="fallbackOccupationName"
        disabled
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="income"
    label="Penghasilan Bulanan"
    always-float
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih Penghasilan (opsional)" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="opt in INCOME_RANGE_OPTIONS"
          :key="opt.value"
          :value="opt.value"
        >
          {{ opt.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <template v-if="!hidePersonal">
    <FloatingField
      v-slot="{ componentField }"
      name="personal.phone"
      label="No. Telepon"
    >
      <FormControl>
        <Input
          maxlength="15"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="personal.email"
      label="Email"
    >
      <FormControl>
        <Input
          type="email"
          v-bind="componentField"
        />
      </FormControl>
    </FloatingField>
  </template>
</template>
