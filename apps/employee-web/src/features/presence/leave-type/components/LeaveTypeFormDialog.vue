<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { toRef } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useLeaveTypeForm } from '../composables/useLeaveTypeForm'
import {
  APPLIES_TO_LABEL,
  TREATMENT_LABEL,
  type CreateLeaveTypeInput,
  type LeaveType,
  type UpdateLeaveTypeInput,
} from '../types'
import LeaveTypeToggleFields from './LeaveTypeToggleFields.vue'

const props = defineProps<{
  open: boolean
  initialData: LeaveType | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateLeaveTypeInput & UpdateLeaveTypeInput]
}>()

const form = useLeaveTypeForm({
  open: toRef(props, 'open'),
  initialData: toRef(props, 'initialData'),
  onSubmit: (payload) => emit('submit', payload),
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="
      form.isEdit.value ? 'Ubah Jenis Izin & Cuti' : 'Tambah Jenis Izin & Cuti'
    "
    description="Atur kode, perlakuan kehadiran, kuota tahunan, dan syarat dokumen."
    submit-label="Simpan"
    :submitting="isSaving"
    @update:open="emit('update:open', $event)"
    @submit="form.submit"
  >
    <div class="grid grid-cols-2 gap-3">
      <FloatingField
        v-slot="{ componentField }"
        name="code"
        label="Kode"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="form.isEdit.value || isSaving"
          />
        </FormControl>
      </FloatingField>
      <FloatingField
        v-slot="{ componentField }"
        name="name"
        label="Nama"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>
    </div>

    <div class="grid grid-cols-2 gap-3">
      <FloatingField
        v-slot="{ value, handleChange }"
        name="treatment"
        label="Perlakuan"
        required
      >
        <Select
          :model-value="String(value ?? 'ON_LEAVE')"
          :disabled="isSaving"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Perlakuan" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="(label, key) in TREATMENT_LABEL"
              :key="key"
              :value="key"
            >
              {{ label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="appliesTo"
        label="Berlaku Untuk"
        required
      >
        <Select
          :model-value="String(value ?? 'EMPLOYEE')"
          :disabled="isSaving"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Subjek" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="(label, key) in APPLIES_TO_LABEL"
              :key="key"
              :value="key"
            >
              {{ label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>
    </div>

    <LeaveTypeToggleFields
      :is-edit="form.isEdit.value"
      :is-saving="isSaving"
      :consumes-quota="Boolean(form.values.consumesQuota)"
      @toggle-quota="form.toggleConsumesQuota"
    />
  </FormDialog>
</template>
