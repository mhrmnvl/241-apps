<script setup lang="ts">
import { computed, ref } from 'vue'
import { AlertCircle } from '@lucide/vue'
import type { SchoolUnitAddress, SchoolUnitProfile } from '../types'
import SchoolLocationDialog from './SchoolLocationDialog.vue'
import SchoolUnitAddressCard from './SchoolUnitAddressCard.vue'
import SchoolUnitIdentityCard from './SchoolUnitIdentityCard.vue'

const props = withDefaults(
  defineProps<{
    schoolUnit: SchoolUnitProfile
    address: SchoolUnitAddress
    isLoading?: boolean
    loadError?: string | null
  }>(),
  {
    isLoading: false,
    loadError: null,
  },
)

const isLocationDialogOpen = ref(false)
const mapTitle = computed(
  () => props.schoolUnit.surname || props.schoolUnit.name,
)
</script>

<template>
  <div class="p-4 sm:p-6">
    <div
      v-if="isLoading"
      class="py-16 text-center text-sm text-muted-foreground flex flex-col items-center justify-center gap-3"
    >
      <div
        class="size-8 animate-spin rounded-full border-2 border-primary border-t-transparent"
      />
      <p>Memuat data unit sekolah...</p>
    </div>

    <div
      v-else-if="loadError"
      class="rounded-xl border border-destructive/20 bg-destructive/5 p-6 text-center"
    >
      <div
        class="mx-auto flex size-12 items-center justify-center rounded-xl bg-destructive/10 text-destructive mb-3"
      >
        <AlertCircle class="size-6" />
      </div>
      <h3 class="text-base font-semibold text-foreground">Gagal Memuat Data</h3>
      <p class="mt-1 text-sm text-muted-foreground">{{ loadError }}</p>
    </div>

    <div
      v-else
      class="space-y-6"
    >
      <SchoolUnitIdentityCard :school-unit="schoolUnit" />
      <SchoolUnitAddressCard
        :address="address"
        :map-title="mapTitle"
        @open-map="isLocationDialogOpen = true"
      />
      <SchoolLocationDialog
        v-model:open="isLocationDialogOpen"
        :address="address"
      />
    </div>
  </div>
</template>
