<script setup lang="ts">
import type { AddressFormState } from '@/features/academic/shared/multi-step-form'
import type { StudentWizardParent } from '../../types'

defineProps<{
  values: {
    name?: string
    nik?: string
    nis?: string
    nisn?: string
  }
  address: AddressFormState
  hasAddress: boolean
  parents: StudentWizardParent[]
}>()
</script>

<template>
  <div class="space-y-4 text-sm">
    <div class="rounded-xl border p-4">
      <p class="mb-2 font-semibold">Profil & Akademik</p>
      <div class="grid gap-1 text-muted-foreground md:grid-cols-2">
        <span>Nama: {{ values.name || '-' }}</span>
        <span>NIK: {{ values.nik || '-' }}</span>
        <span>NIS: {{ values.nis || '-' }}</span>
        <span>NISN: {{ values.nisn || '-' }}</span>
      </div>
    </div>

    <div class="rounded-xl border p-4">
      <p class="mb-1 font-semibold">Alamat</p>
      <p class="text-muted-foreground">
        {{
          hasAddress
            ? `${address.street}, RT ${address.rt}/RW ${address.rw}, ${address.village}, ${address.district}, ${address.city}, ${address.province} ${address.postalCode}`
            : 'Dilewati'
        }}
      </p>
    </div>

    <div class="rounded-xl border p-4">
      <p class="mb-1 font-semibold">Orang Tua / Wali</p>
      <p class="text-muted-foreground">
        {{ parents.length > 0 ? `${parents.length} data` : 'Dilewati' }}
      </p>
    </div>
  </div>
</template>
