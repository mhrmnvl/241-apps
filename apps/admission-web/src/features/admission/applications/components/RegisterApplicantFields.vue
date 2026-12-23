<script setup lang="ts">
import { vDigits } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import AdmissionPlacementFields from '../../shared/components/AdmissionPlacementFields.vue'
import type { AdmissionGradeDto } from '../../shared/types'
import type { ActiveWaveDto } from '../types'

defineProps<{
  waves: ActiveWaveDto[]
  grades: AdmissionGradeDto[]
  isSubmitting: boolean
  errorMessage: string | null
}>()

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}
</script>

<template>
  <AdmissionField
    v-slot="{ componentField }"
    name="fullName"
    label="Nama Lengkap Calon Santri"
    required
    class="sm:col-span-2"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="isSubmitting"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="email"
    label="Email"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        type="email"
        :disabled="isSubmitting"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="phone"
    label="No. HP (Opsional)"
  >
    <FormControl>
      <Input
        v-digits.phone
        v-bind="componentField"
        inputmode="tel"
        maxlength="15"
        :disabled="isSubmitting"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="password"
    label="Kata Sandi"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        type="password"
        :disabled="isSubmitting"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="passwordConfirm"
    label="Konfirmasi Kata Sandi"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        type="password"
        :disabled="isSubmitting"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange }"
    name="waveId"
    label="Gelombang"
    required
    class="sm:col-span-2"
  >
    <Select
      :model-value="toStr(value)"
      :disabled="isSubmitting || waves.length === 0"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="wave in waves"
          :key="wave.id"
          :value="wave.id"
        >
          {{ wave.name }} ({{ wave.code }})
        </SelectItem>
      </SelectContent>
    </Select>
  </AdmissionField>

  <AdmissionPlacementFields
    :grades="grades"
    :disabled="isSubmitting"
  />

  <div
    v-if="waves.length === 0"
    class="rounded-md border p-3 text-control text-muted-foreground sm:col-span-2"
  >
    Tidak ada gelombang yang dibuka saat ini.
  </div>

  <Alert
    v-if="errorMessage"
    variant="destructive"
    class="sm:col-span-2"
  >
    <AlertDescription>{{ errorMessage }}</AlertDescription>
  </Alert>
</template>
