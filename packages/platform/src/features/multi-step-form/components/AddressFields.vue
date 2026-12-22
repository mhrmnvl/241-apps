<script setup lang="ts">
import { ref } from 'vue'
import {
  EMPTY_REGION_CODES,
  RegionSelect,
  type RegionCodes,
  type RegionNames,
} from '@mts241alikhlash/platform/address'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type { AddressFormState } from '../types'

const address = defineModel<AddressFormState>({ required: true })

const regionCodes = ref<RegionCodes>({ ...EMPTY_REGION_CODES })

function handleRegionNames(names: RegionNames) {
  address.value.province = names.province
  address.value.city = names.city
  address.value.district = names.district
  address.value.village = names.village
}
</script>

<template>
  <div class="space-y-4">
    <p class="text-xs text-muted-foreground">
      Opsional. Jika diisi, lengkapi jalan, RT, RW, wilayah administratif, dan
      kode pos.
    </p>
    <div class="grid items-start gap-4 md:grid-cols-2">
      <div class="md:col-span-2">
        <FloatingLabelField
          label="Jalan / Alamat"
          for="student-address-street"
          :has-value="Boolean(address.street)"
        >
          <Input
            id="student-address-street"
            v-model="address.street"
            placeholder="Nama jalan, nomor rumah"
          />
        </FloatingLabelField>
      </div>

      <FloatingLabelField
        label="RT"
        for="student-address-rt"
        :has-value="Boolean(address.rt)"
      >
        <Input
          id="student-address-rt"
          v-model="address.rt"
          placeholder="Contoh: 001"
          maxlength="5"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="RW"
        for="student-address-rw"
        :has-value="Boolean(address.rw)"
      >
        <Input
          id="student-address-rw"
          v-model="address.rw"
          placeholder="Contoh: 002"
          maxlength="5"
        />
      </FloatingLabelField>

      <div class="md:col-span-2">
        <RegionSelect
          v-model="regionCodes"
          @update:names="handleRegionNames"
        />
      </div>

      <FloatingLabelField
        label="Kode Pos"
        for="student-address-postal"
        :has-value="Boolean(address.postalCode)"
      >
        <Input
          id="student-address-postal"
          v-model="address.postalCode"
          placeholder="5 digit kode pos"
          maxlength="10"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Negara"
        for="student-address-country"
        :has-value="Boolean(address.country)"
      >
        <Input
          id="student-address-country"
          v-model="address.country"
          placeholder="Indonesia"
        />
      </FloatingLabelField>
    </div>
  </div>
</template>
