<script setup lang="ts">
import { vDigits } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { computed, ref, watch } from 'vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import RegionSelect from '../../shared/components/RegionSelect.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import type { RegionCodes } from '../../shared/types'
import { addressSchema } from '../schemas/addressAndSchoolSchemas'
import { addressOwnerOf } from '../schemas/commonSchemas'
import type { AddressForm, ParentForm } from '../types'
import AddressLogisticsFields from './AddressLogisticsFields.vue'
import ParentAddresses from './ParentAddresses.vue'

defineProps<{
  editable: boolean
}>()

const model = defineModel<AddressForm>({ required: true })
const parents = defineModel<ParentForm[]>('parents', { required: true })
const formOptions = useFormOptions()

const addressOwner = computed(
  () =>
    PARENT_RELATION_LABELS[
      addressOwnerOf(
        parents.value,
        formOptions.data.value?.parentLifeStatuses ?? [],
      )
    ] ?? 'Ayah',
)
const parentAddressesRef = ref<{
  validate: () => Promise<{ valid: boolean }>
} | null>(null)

const { values, errors, validate, setValues } = useForm({
  validationSchema: toTypedSchema(addressSchema),
  initialValues: model.value,
})

watch(model, (next) => setValues(next, false))
watch(values, (next) => Object.assign(model.value, next), { deep: true })

function regionOf(): RegionCodes {
  return {
    provinceCode: values.provinceCode ?? '',
    regencyCode: values.regencyCode ?? '',
    districtCode: values.districtCode ?? '',
    villageCode: values.villageCode ?? '',
  }
}

const attempted = ref(false)
const regionInvalid = computed(
  () =>
    attempted.value &&
    Boolean(
      errors.value.provinceCode ||
      errors.value.regencyCode ||
      errors.value.districtCode ||
      errors.value.villageCode,
    ),
)

async function validateAll(): Promise<{ valid: boolean }> {
  attempted.value = true
  const [own, others] = await Promise.all([
    validate(),
    parentAddressesRef.value?.validate() ?? Promise.resolve({ valid: true }),
  ])
  return { valid: own.valid && others.valid }
}

defineExpose({ validate: validateAll })
</script>

<template>
  <div class="space-y-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="md">Alamat {{ addressOwner }}</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="grid gap-x-4 gap-y-1 sm:grid-cols-2"
      >
        <AdmissionField
          v-slot="{ componentField }"
          name="street"
          label="Alamat (Jalan)"
          required
          class="sm:col-span-2"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              :disabled="!editable"
            />
          </FormControl>
        </AdmissionField>

        <div class="grid grid-cols-2 gap-x-4 gap-y-1">
          <AdmissionField
            v-slot="{ componentField }"
            name="rt"
            label="RT"
            required
          >
            <FormControl>
              <Input
                v-digits
                v-bind="componentField"
                inputmode="numeric"
                maxlength="3"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            name="rw"
            label="RW"
            required
          >
            <FormControl>
              <Input
                v-digits
                v-bind="componentField"
                inputmode="numeric"
                maxlength="3"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>
        </div>

        <AdmissionField
          v-slot="{ componentField }"
          name="postalCode"
          label="Kode Pos"
          required
        >
          <FormControl>
            <Input
              v-digits
              v-bind="componentField"
              inputmode="numeric"
              maxlength="5"
              :disabled="!editable"
            />
          </FormControl>
        </AdmissionField>

        <div class="sm:col-span-2">
          <RegionSelect
            :model-value="regionOf()"
            :disabled="!editable"
            :invalid="regionInvalid"
            @update:model-value="setValues($event, attempted)"
          />
        </div>

        <AddressLogisticsFields :editable="editable" />
      </CardContent>
    </Card>

    <ParentAddresses
      ref="parentAddressesRef"
      v-model="parents"
      :editable="editable"
    />
  </div>
</template>
