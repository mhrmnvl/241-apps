<script setup lang="ts">
import { GENDER_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { DatePicker } from '@mts241alikhlash/ui'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { watch } from 'vue'
import { vDigits } from '@/shared/vDigits'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import OptionSelect from '../../shared/components/OptionSelect.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { personalSchema } from '../schemas/personalSchema'
import type { PersonalForm } from '../types'
import PersonalExtraFields from './PersonalExtraFields.vue'

defineProps<{
  editable: boolean
}>()

const model = defineModel<PersonalForm>({ required: true })
const formOptions = useFormOptions()

const { values, validate, setValues } = useForm({
  validationSchema: toTypedSchema(personalSchema),
  initialValues: model.value,
})

watch(model, (next) => setValues(next, false))
watch(values, (next) => Object.assign(model.value, next), { deep: true })

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}

defineExpose({ validate })
</script>

<template>
  <div class="grid gap-x-4 gap-y-1 sm:grid-cols-2">
    <AdmissionField
      v-slot="{ componentField }"
      name="fullName"
      label="Nama Lengkap"
      required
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
      name="nickname"
      label="Nama Panggilan"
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
      name="birthPlace"
      label="Tempat Lahir"
      required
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
      name="birthDate"
      label="Tanggal Lahir"
      required
      always-float
    >
      <FormControl>
        <div class="birth-date-picker">
          <DatePicker
            :model-value="toStr(value)"
            min-date="2000-01-01"
            placeholder=""
            :disabled="!editable"
            @update:model-value="setValue"
          />
        </div>
      </FormControl>
    </AdmissionField>

    <AdmissionField
      v-slot="{ componentField }"
      name="nik"
      label="NIK"
      required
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
      v-slot="{ componentField }"
      name="nisn"
      label="NISN"
    >
      <FormControl>
        <Input
          v-digits
          v-bind="componentField"
          inputmode="numeric"
          maxlength="10"
          :disabled="!editable"
        />
      </FormControl>
    </AdmissionField>

    <AdmissionField
      v-slot="{ value, handleChange }"
      name="gender"
      label="Jenis Kelamin"
      required
    >
      <Select
        :model-value="toStr(value)"
        :disabled="!editable"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger
            class="w-full aria-invalid:data-[placeholder]:text-destructive"
          >
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="MALE">{{ GENDER_LABELS.MALE }}</SelectItem>
          <SelectItem value="FEMALE">{{ GENDER_LABELS.FEMALE }}</SelectItem>
        </SelectContent>
      </Select>
    </AdmissionField>

    <AdmissionField
      v-slot="{ value, handleChange, errorMessage }"
      name="religionId"
      label="Agama"
      required
    >
      <OptionSelect
        label="Agama"
        :model-value="toStr(value)"
        :options="formOptions.data.value?.religions ?? []"
        :invalid="!!errorMessage"
        :disabled="!editable"
        @update:model-value="handleChange"
      />
    </AdmissionField>

    <PersonalExtraFields :editable="editable" />
  </div>
</template>
