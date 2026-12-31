<script setup lang="ts">
import { computed } from 'vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  FloatingField,
  FormControl,
  FormDescription,
} from '@mts241alikhlash/ui/form'
import { useMessageEmployees } from '../composables/useMessageEmployees'

const props = defineProps<{ isFixed: boolean }>()

const { query, options } = useMessageEmployees()
const placeholder = computed(() => {
  if (query.isPending.value) return 'Memuat pegawai...'
  return props.isFixed ? 'Tidak ada di daftar pegawai' : 'Pilih pegawai'
})
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="employeeId"
    label="Pegawai"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="options"
        :disabled="isFixed || !query.data.value"
        :placeholder="placeholder"
        search-placeholder="Cari pegawai..."
        empty-text="Pegawai tidak ditemukan."
        @update:model-value="(id) => handleChange(id ?? '')"
      />
    </FormControl>
    <FormDescription v-if="query.isLoadingError.value">
      Daftar pegawai tidak bisa dibuka.
      <Button
        type="button"
        variant="link"
        size="sm"
        :disabled="query.isFetching.value"
        @click="void query.refetch()"
      >
        Coba lagi
      </Button>
    </FormDescription>
    <FormDescription v-else-if="isFixed">
      Pegawai tidak bisa diganti. Untuk pegawai lain, buat pesan baru.
    </FormDescription>
    <FormDescription v-else>
      Nama dan jabatan diambil dari aplikasi pegawai. Setiap pegawai punya satu
      pesan.
    </FormDescription>
  </FloatingField>
</template>
