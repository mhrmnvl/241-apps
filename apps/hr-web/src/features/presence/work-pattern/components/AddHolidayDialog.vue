<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { DatePicker, FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { staffHolidayTypedSchema } from '../schemas/workPatternSchemas'
import type { StaffHoliday } from '../types'

const props = defineProps<{
  open: boolean
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [day: StaffHoliday]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: staffHolidayTypedSchema,
  initialValues: { date: todayWib(), name: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { date: todayWib(), name: '' } })
  },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', values)
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Hari Libur Pegawai"
    description="Khusus pegawai. Libur sekolah diatur di Kalender Akademik."
    submit-label="Simpan"
    :submitting="isSaving"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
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
          allow-future-dates
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Keterangan"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="150"
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
