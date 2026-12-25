<script setup lang="ts">
import { computed } from 'vue'
import ReadOnlyFields from './ReadOnlyFields.vue'
import type { AddressRecord } from '../../address'

const props = defineProps<{ address: AddressRecord | null }>()

const fields = computed(() => [
  { label: 'Jalan / Dusun', value: props.address?.street, wide: true },
  { label: 'RT', value: props.address?.rt },
  { label: 'RW', value: props.address?.rw },
  { label: 'Desa / Kelurahan', value: props.address?.village },
  { label: 'Kecamatan', value: props.address?.district },
  { label: 'Kabupaten / Kota', value: props.address?.city },
  { label: 'Provinsi', value: props.address?.province },
  { label: 'Negara', value: props.address?.country },
  { label: 'Kode Pos', value: props.address?.postalCode },
])
</script>

<template>
  <ReadOnlyFields :fields="fields" />
</template>
