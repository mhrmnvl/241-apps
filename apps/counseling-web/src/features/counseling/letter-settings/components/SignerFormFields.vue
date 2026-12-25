<script setup lang="ts">
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { EmployeeRef } from '@/features/counseling/references/types'
import { SIGNER_ROLE_SLOT_LABELS } from '@/shared/labels'
import type { SignerRoleSlot } from '../types'

defineProps<{
  employees: readonly EmployeeRef[]
  linked: boolean
  disabled?: boolean
}>()

const emit = defineEmits<{
  employeePicked: [employeeId: string]
}>()

const roleSlots: readonly SignerRoleSlot[] = [
  'PRINCIPAL',
  'STUDENT_AFFAIRS',
  'COUNSELOR',
  'OTHER',
]

function onEmployeeChange(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  const resolved = next === 'NONE' ? '' : next
  handleChange(resolved)
  emit('employeePicked', resolved)
}
</script>

<template>
  <FloatingField
    v-if="employees.length > 0"
    v-slot="{ value, handleChange }"
    name="employeeId"
    label="Ambil dari Pegawai"
    always-float
  >
    <Select
      :model-value="typeof value === 'string' && value ? value : 'NONE'"
      :disabled="disabled"
      @update:model-value="onEmployeeChange($event, handleChange)"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih pegawai untuk isi otomatis" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Isi manual tanpa tautan pegawai</SelectItem>
        <SelectItem
          v-for="emp in employees"
          :key="emp.id"
          :value="emp.id"
        >
          {{ emp.fullName || emp.userId }}{{ emp.nip ? ` · ${emp.nip}` : '' }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="roleSlot"
    label="Slot Jabatan"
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
          <SelectValue placeholder="Pilih slot jabatan" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="slot in roleSlots"
          :key="slot"
          :value="slot"
        >
          {{ SIGNER_ROLE_SLOT_LABELS[slot] }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Lengkap &amp; Gelar"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="150"
          :disabled="disabled || linked"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="title"
      label="Jabatan Tercetak"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="150"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="nip"
    label="NIP / NUPTK"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        maxlength="50"
        :disabled="disabled || linked"
      />
    </FormControl>
  </FloatingField>

  <div class="flex flex-wrap gap-6 pt-1">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="isDefault"
      label="Default Slot"
      hide-label
    >
      <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
        <Checkbox
          :model-value="Boolean(value)"
          :disabled="disabled"
          @update:model-value="handleChange(Boolean($event))"
        />
        <span>Jadikan penandatangan default untuk slot ini</span>
      </Label>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="isActive"
      label="Status Aktif"
      hide-label
    >
      <Label class="flex cursor-pointer items-center gap-2 text-sm font-normal">
        <Checkbox
          :model-value="Boolean(value)"
          :disabled="disabled"
          @update:model-value="handleChange(Boolean($event))"
        />
        <span>Aktif</span>
      </Label>
    </FloatingField>
  </div>
</template>
