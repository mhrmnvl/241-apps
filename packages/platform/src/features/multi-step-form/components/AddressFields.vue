<script setup lang="ts">
import { computed } from 'vue'
import { RegionSelect, type RegionCodes, type RegionNames } from '../../address'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type { AddressFormState } from '../types'

const address = defineModel<AddressFormState>({ required: true })

const regionCodes = computed<RegionCodes>(() => ({
  provinceCode: address.value.provinceCode,
  regencyCode: address.value.regencyCode,
  districtCode: address.value.districtCode,
  villageCode: address.value.villageCode,
}))

function setRegionCodes(codes: RegionCodes) {
  Object.assign(address.value, codes)
}

function setRegionNames(names: RegionNames) {
  Object.assign(address.value, names)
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
          for="address-street"
          :has-value="Boolean(address.street)"
        >
          <Input
            id="address-street"
            v-model="address.street"
            placeholder="Nama jalan, nomor rumah"
          />
        </FloatingLabelField>
      </div>

      <FloatingLabelField
        label="RT"
        for="address-rt"
        :has-value="Boolean(address.rt)"
      >
        <Input
          id="address-rt"
          v-model="address.rt"
          placeholder="Contoh: 001"
          maxlength="5"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="RW"
        for="address-rw"
        :has-value="Boolean(address.rw)"
      >
        <Input
          id="address-rw"
          v-model="address.rw"
          placeholder="Contoh: 002"
          maxlength="5"
        />
      </FloatingLabelField>

      <div class="md:col-span-2">
        <RegionSelect
          :model-value="regionCodes"
          @update:model-value="setRegionCodes"
          @update:names="setRegionNames"
        />
      </div>

      <FloatingLabelField
        label="Kode Pos"
        for="address-postal"
        :has-value="Boolean(address.postalCode)"
      >
        <Input
          id="address-postal"
          v-model="address.postalCode"
          placeholder="5 digit kode pos"
          maxlength="10"
        />
      </FloatingLabelField>

      <FloatingLabelField
        label="Negara"
        for="address-country"
        :has-value="Boolean(address.country)"
      >
        <Input
          id="address-country"
          v-model="address.country"
          placeholder="Indonesia"
        />
      </FloatingLabelField>
    </div>
  </div>
</template>
