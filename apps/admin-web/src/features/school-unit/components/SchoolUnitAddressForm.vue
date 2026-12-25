<script setup lang="ts">
import { watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { schoolUnitAddressSchema } from '../schemas/schoolUnitSchemas'
import type { CreateAddressPayload, SchoolUnitAddress } from '../types'

const props = defineProps<{
  address: SchoolUnitAddress
  formError: string | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  save: [payload: CreateAddressPayload]
}>()

const ADDRESS_FIELDS = [
  { name: 'rt', label: 'RT', required: false },
  { name: 'rw', label: 'RW', required: false },
  { name: 'village', label: 'Kelurahan / Desa', required: true },
  { name: 'district', label: 'Kecamatan', required: true },
  { name: 'city', label: 'Kota / Kabupaten', required: true },
  { name: 'province', label: 'Provinsi', required: true },
  { name: 'country', label: 'Negara', required: true },
  { name: 'postalCode', label: 'Kode Pos', required: true },
] as const

const COORDINATE_FIELDS = [
  { name: 'latitude', label: 'Latitude' },
  { name: 'longitude', label: 'Longitude' },
] as const

const { handleSubmit, resetForm } = useForm({
  validationSchema: schoolUnitAddressSchema(() => props.address),
  initialValues: {
    street: '',
    rt: '',
    rw: '',
    village: '',
    district: '',
    city: '',
    province: '',
    country: 'Indonesia',
    postalCode: '',
    latitude: null as number | string | null,
    longitude: null as number | string | null,
  },
})

watch(
  () => props.address,
  (addr) => {
    resetForm({
      values: {
        street: addr.street,
        rt: addr.rt,
        rw: addr.rw,
        village: addr.village,
        district: addr.district,
        city: addr.city,
        province: addr.province,
        country: addr.country || 'Indonesia',
        postalCode: addr.postalCode,
        latitude: addr.latitude,
        longitude: addr.longitude,
      },
    })
  },
  { immediate: true, deep: true },
)

const onSave = handleSubmit((values) => {
  emit('save', {
    street: values.street,
    rt: values.rt ?? '',
    rw: values.rw ?? '',
    village: values.village,
    district: values.district,
    city: values.city,
    province: values.province,
    country: values.country || 'Indonesia',
    postalCode: values.postalCode,
    latitude: values.latitude,
    longitude: values.longitude,
  })
})
</script>

<template>
  <form
    class="space-y-4"
    @submit.prevent="onSave"
  >
    <Alert
      v-if="formError"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <div class="grid gap-4 md:grid-cols-2">
      <FloatingField
        v-slot="{ componentField }"
        name="street"
        label="Alamat"
        required
        class="md:col-span-2"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-for="field in ADDRESS_FIELDS"
        :key="field.name"
        v-slot="{ componentField }"
        :name="field.name"
        :label="field.label"
        :required="field.required"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-for="field in COORDINATE_FIELDS"
        :key="field.name"
        v-slot="{ componentField }"
        :name="field.name"
        :label="field.label"
      >
        <FormControl>
          <Input
            type="text"
            inputmode="decimal"
            v-bind="componentField"
            :disabled="isSaving"
          />
        </FormControl>
      </FloatingField>
    </div>
  </form>
</template>
