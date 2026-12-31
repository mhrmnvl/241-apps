<script setup lang="ts">
import { computed } from 'vue'
import { SAFETY_GUIDES } from '@/features/landing/data/schoolGuides'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type { SchoolProfileFormValues } from '../types'
import { exampleSafetyGuides } from '../utils/profileExamples'
import ProfileExampleButton from './ProfileExampleButton.vue'
import ProfileTextField from './ProfileTextField.vue'

const props = defineProps<{
  values: SchoolProfileFormValues
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()

const isStarted = computed(() =>
  Object.values(props.values.safetyGuides).some((steps) => steps !== ''),
)
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <p class="text-xs text-muted-foreground">
        Langkah saat ada perundungan, satu per baris, paling banyak enam. Tampil
        di halaman Layanan. Peran yang kosong memakai teks yang sudah ada di
        situs.
      </p>
      <ProfileExampleButton
        :replaces="isStarted ? 'Langkah ketiga peran' : null"
        :disabled="disabled"
        @fill="helpers.setPart('safetyGuides', exampleSafetyGuides())"
      />
    </div>
    <ProfileTextField
      v-for="guide in SAFETY_GUIDES"
      :key="guide.id"
      :name="`safetyGuides.${guide.id}`"
      :label="guide.label"
      :rows="5"
      optional
      :disabled="disabled"
    />
  </div>
</template>
