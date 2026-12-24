<script setup lang="ts">
import { watch } from 'vue'
import { Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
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
  cancel: []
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
  <div>
    <div class="px-6 pt-4 pb-6">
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

      <p
        v-if="formError"
        class="text-sm font-medium text-destructive mt-4"
      >
        {{ formError }}
      </p>
    </div>

    <div
      class="px-6 py-4 border-t bg-muted/20 flex items-center justify-end gap-2"
    >
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <Button
        type="button"
        data-testid="save-address-button"
        :disabled="isSaving"
        @click="onSave"
      >
        <Loader2
          v-if="isSaving"
          class="size-4 animate-spin"
        />
        {{ isSaving ? 'Menyimpan...' : 'Simpan & Selesai' }}
      </Button>
    </div>
  </div>
</template>
