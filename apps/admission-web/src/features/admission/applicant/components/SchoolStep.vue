<script setup lang="ts">
import { vDigits } from '@mts241alikhlash/ui'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { watch } from 'vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { schoolSchema } from '../schemas/addressAndSchoolSchemas'
import type { SchoolForm } from '../types'

defineProps<{
  editable: boolean
}>()

const model = defineModel<SchoolForm>({ required: true })

const { values, validate, setValues } = useForm({
  validationSchema: toTypedSchema(schoolSchema),
  initialValues: model.value,
})

watch(model, (next) => setValues(next, false))
watch(values, (next) => Object.assign(model.value, next), { deep: true })

defineExpose({ validate })
</script>

<template>
  <div class="grid gap-x-4 gap-y-1 sm:grid-cols-2">
    <AdmissionField
      v-slot="{ componentField }"
      name="previousSchoolName"
      label="Nama Sekolah Asal"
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
      name="previousSchoolNpsn"
      label="NPSN"
    >
      <FormControl>
        <Input
          v-digits
          v-bind="componentField"
          inputmode="numeric"
          maxlength="8"
          :disabled="!editable"
        />
      </FormControl>
    </AdmissionField>

    <AdmissionField
      v-slot="{ componentField }"
      name="previousSchoolAddress"
      label="Alamat Sekolah"
      class="sm:col-span-2"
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
      name="graduationYear"
      label="Tahun Lulus"
      required
    >
      <FormControl>
        <Input
          v-digits
          v-bind="componentField"
          inputmode="numeric"
          maxlength="4"
          :disabled="!editable"
        />
      </FormControl>
    </AdmissionField>
  </div>
</template>
