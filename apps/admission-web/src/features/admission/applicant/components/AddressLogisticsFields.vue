<script setup lang="ts">
import OptionSelect from '../../shared/components/OptionSelect.vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'

defineProps<{
  editable: boolean
}>()

const formOptions = useFormOptions()

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}
</script>

<template>
  <AdmissionField
    v-slot="{ value, handleChange, errorMessage }"
    name="studentResidenceId"
    label="Status Tempat Tinggal"
    required
  >
    <OptionSelect
      label="Status Tempat Tinggal"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.studentResidences ?? []"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange, errorMessage }"
    name="travelDistanceId"
    label="Jarak ke Sekolah"
    required
  >
    <OptionSelect
      label="Jarak ke Sekolah"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.travelDistances ?? []"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange, errorMessage }"
    name="travelTimeId"
    label="Waktu Tempuh"
    required
  >
    <OptionSelect
      label="Waktu Tempuh"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.travelTimes ?? []"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange, errorMessage }"
    name="transportationId"
    label="Transportasi"
    required
  >
    <OptionSelect
      label="Transportasi"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.transportations ?? []"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>
</template>
