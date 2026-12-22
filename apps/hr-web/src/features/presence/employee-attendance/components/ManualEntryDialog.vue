<script setup lang="ts">
import { computed, watch } from 'vue'
import {
  AppCombobox,
  DatePicker,
  FormDialog,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { useEmployeeLookup } from '@/features/lookup/composables/useLookups'
import { DAY_STATUS_LABEL, TIME_LABELS } from '../labels'
import {
  buildManualEntryPayload,
  defaultManualEntryValues,
  manualEntryTypedSchema,
} from '../schemas/attendanceSchemas'
import type { CreateDailyPresenceInput } from '../types'

const props = defineProps<{
  open: boolean
  defaultDate: string
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateDailyPresenceInput]
}>()

const employeesQuery = useEmployeeLookup()
const employeeOptions = computed<ComboboxOption[]>(() =>
  (employeesQuery.data.value ?? []).map((emp) => ({
    value: emp.userId,
    label: `${emp.name} (${emp.username})`,
  })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: manualEntryTypedSchema,
  initialValues: defaultManualEntryValues(props.defaultDate),
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen)
      resetForm({ values: defaultManualEntryValues(props.defaultDate) })
  },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', buildManualEntryPayload(values))
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Catat Kehadiran Manual"
    description="Catat kehadiran pegawai secara manual (waktu WIB / Asia/Jakarta)."
    submit-label="Simpan"
    :submitting="isSaving"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="userId"
      label="Pegawai"
      required
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="String(value ?? '')"
          :options="employeeOptions"
          placeholder="Pilih Pegawai"
          search-placeholder="Cari nama atau NIP pegawai..."
          empty-text="Pegawai tidak ditemukan."
          :disabled="employeesQuery.isPending.value || isSaving"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <div class="grid grid-cols-2 gap-4">
      <FloatingField
        v-slot="{ value, handleChange }"
        name="date"
        label="Tanggal"
        required
        always-float
      >
        <FormControl>
          <DatePicker
            :model-value="String(value ?? '')"
            @update:model-value="handleChange"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="status"
        label="Status"
        required
      >
        <Select
          :model-value="String(value ?? 'PRESENT')"
          :disabled="isSaving"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Pilih status" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="(label, key) in DAY_STATUS_LABEL"
              :key="key"
              :value="key"
            >
              {{ label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>
    </div>

    <div class="grid grid-cols-2 gap-4">
      <FloatingField
        v-for="(label, name) in TIME_LABELS"
        :key="name"
        v-slot="{ componentField }"
        :name="name"
        :label="label"
        always-float
      >
        <FormControl>
          <Input
            type="time"
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>
    </div>

    <FloatingField
      v-slot="{ componentField }"
      name="reason"
      label="Alasan pencatatan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="2"
          class="resize-none"
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
