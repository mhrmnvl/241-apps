<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { computed } from 'vue'
import { vDigits } from '@/shared/vDigits'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import OptionSelect from '../../shared/components/OptionSelect.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { LIFE_STATUS } from '../../shared/constants'
import { isAlive, isGone } from '../schemas/commonSchemas'
import type { ParentForm } from '../types'

const props = defineProps<{
  parent: ParentForm
  index: number
  editable: boolean
  maxBirthDate: string
}>()

const formOptions = useFormOptions()
const lifeStatuses = computed(
  () => formOptions.data.value?.parentLifeStatuses ?? [],
)
const gone = computed(() =>
  isGone(lifeStatuses.value, props.parent.lifeStatusId),
)
const nikRequired = computed(
  () =>
    props.parent.isPrimary ||
    (props.parent.relation !== 'GUARDIAN' &&
      isAlive(lifeStatuses.value, props.parent.lifeStatusId)),
)
const nameRequired = computed(
  () =>
    !(
      props.parent.relation !== 'GUARDIAN' &&
      lifeStatuses.value.find((s) => s.id === props.parent.lifeStatusId)
        ?.name === LIFE_STATUS.unknown
    ),
)

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}
</script>

<template>
  <AdmissionField
    v-slot="{ componentField }"
    :name="`parents[${index}].name`"
    label="Nama Lengkap"
    :required="nameRequired"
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
    :name="`parents[${index}].nik`"
    label="NIK"
    :required="nikRequired"
  >
    <FormControl>
      <Input
        v-digits
        v-bind="componentField"
        inputmode="numeric"
        maxlength="16"
        :disabled="!editable"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-if="parent.relation !== 'GUARDIAN'"
    v-slot="{ value, handleChange, errorMessage }"
    :name="`parents[${index}].lifeStatusId`"
    label="Status Hidup"
    required
  >
    <OptionSelect
      label="Status Hidup"
      :model-value="toStr(value)"
      :options="lifeStatuses"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    :name="`parents[${index}].birthPlace`"
    label="Tempat Lahir"
    :required="parent.isPrimary"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="!editable"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, setValue }"
    :name="`parents[${index}].birthDate`"
    label="Tanggal Lahir"
    :required="parent.isPrimary"
    always-float
  >
    <FormControl>
      <div class="birth-date-picker">
        <DatePicker
          :model-value="toStr(value)"
          min-date="1940-01-01"
          :max-date="maxBirthDate"
          placeholder=""
          :disabled="!editable"
          @update:model-value="setValue"
        />
      </div>
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-if="!gone"
    v-slot="{ componentField }"
    :name="`parents[${index}].phone`"
    label="No. HP"
    :required="parent.isPrimary"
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
    v-slot="{ value, handleChange }"
    :name="`parents[${index}].educationId`"
    label="Pendidikan Terakhir"
  >
    <OptionSelect
      label="Pendidikan Terakhir"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.educations ?? []"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange, errorMessage }"
    :name="`parents[${index}].occupationId`"
    label="Pekerjaan"
    :required="parent.isPrimary"
  >
    <OptionSelect
      label="Pekerjaan"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.occupations ?? []"
      :invalid="!!errorMessage"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-if="!gone"
    v-slot="{ value, handleChange }"
    :name="`parents[${index}].incomeRangeId`"
    label="Penghasilan per Bulan"
  >
    <OptionSelect
      label="Penghasilan per Bulan"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.incomeRanges ?? []"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-if="!gone"
    v-slot="{ value, handleChange }"
    :name="`parents[${index}].domicileId`"
    label="Domisili"
  >
    <OptionSelect
      label="Domisili"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.domiciles ?? []"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>

  <AdmissionField
    v-if="!gone"
    v-slot="{ value, handleChange }"
    :name="`parents[${index}].residenceId`"
    label="Status Tempat Tinggal"
  >
    <OptionSelect
      label="Status Tempat Tinggal"
      :model-value="toStr(value)"
      :options="formOptions.data.value?.parentResidences ?? []"
      :disabled="!editable"
      @update:model-value="handleChange"
    />
  </AdmissionField>
</template>
