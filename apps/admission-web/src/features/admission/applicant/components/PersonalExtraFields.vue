<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { vDigits } from '@/shared/vDigits'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import OptionSelect from '../../shared/components/OptionSelect.vue'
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
    v-slot="{ componentField }"
    name="childOrder"
    label="Anak ke-"
  >
    <FormControl>
      <Input
        v-digits
        v-bind="componentField"
        inputmode="numeric"
        maxlength="2"
        :disabled="!editable"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, setValue }"
    name="siblingCount"
    label="Jumlah Saudara"
  >
    <FormControl>
      <FormattedNumberInput
        name="siblingCount"
        :model-value="toStr(value)"
        suffix=" orang"
        :max-digits="2"
        :disabled="!editable"
        @update:model-value="setValue"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="phone"
    label="No. HP"
  >
    <FormControl>
      <Input
        v-digits.phone
        v-bind="componentField"
        inputmode="tel"
        maxlength="20"
        :disabled="!editable"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="hobby"
    label="Hobi"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="!editable"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="aspiration"
    label="Cita-cita"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="!editable"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange, errorMessage }"
    name="financingSourceId"
    label="Yang Membiayai Sekolah"
    required
  >
    <OptionSelect
      label="Yang Membiayai Sekolah"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.financingSources ?? []"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange }"
    name="disabilityTypeId"
    label="Kebutuhan Disabilitas"
  >
    <OptionSelect
      label="Kebutuhan Disabilitas"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.disabilityTypes ?? []"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange }"
    name="specialNeedId"
    label="Kebutuhan Khusus"
  >
    <OptionSelect
      label="Kebutuhan Khusus"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.specialNeeds ?? []"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>
</template>
