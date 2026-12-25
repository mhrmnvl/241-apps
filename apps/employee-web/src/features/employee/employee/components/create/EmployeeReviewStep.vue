<script setup lang="ts">
import { computed } from 'vue'
import type { AddressFormState } from '@mts241alikhlash/platform/multi-step-form'
import type { EmployeePositionInput } from '../../types'

const props = defineProps<{
  values: {
    name?: string
    nik?: string
    nip?: string
    nuptk?: string
  }
  address: AddressFormState
  hasAddress: boolean
  extraPositions: EmployeePositionInput[]
}>()

const addressLine = computed(() =>
  [
    props.address.street,
    props.address.village,
    props.address.district,
    props.address.city,
    props.address.province,
  ]
    .filter(Boolean)
    .join(', '),
)
</script>

<template>
  <div class="space-y-4 text-sm">
    <div class="rounded-xl border p-4">
      <p class="mb-2 font-semibold">Profil & Kepegawaian</p>
      <div class="grid gap-1 text-muted-foreground md:grid-cols-2">
        <span>Nama: {{ values.name || '-' }}</span>
        <span>NIK: {{ values.nik || '-' }}</span>
        <span>NIP: {{ values.nip || '-' }}</span>
        <span>NUPTK: {{ values.nuptk || '-' }}</span>
      </div>
    </div>
    <div class="rounded-xl border p-4">
      <p class="mb-1 font-semibold">Alamat</p>
      <p class="text-muted-foreground">
        {{ hasAddress ? addressLine : 'Dilewati' }}
      </p>
    </div>
    <div class="rounded-xl border p-4">
      <p class="mb-1 font-semibold">Jabatan Tambahan</p>
      <p class="text-muted-foreground">
        {{
          extraPositions.length > 0
            ? `${extraPositions.length} jabatan`
            : 'Dilewati'
        }}
      </p>
    </div>
  </div>
</template>
