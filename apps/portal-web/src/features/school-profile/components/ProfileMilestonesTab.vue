<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_MILESTONES } from '../schemas/schoolLifeFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import ProfileListEditor from './ProfileListEditor.vue'
import ProfileTextField from './ProfileTextField.vue'

defineProps<{
  values: SchoolProfileFormValues
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()
</script>

<template>
  <ProfileListEditor
    v-slot="{ row }"
    path="milestones"
    noun="perhentian"
    hint="Kisah madrasah dari awal berdiri, berurutan dari yang paling lama. Tampil di halaman Profil."
    :names="values.milestones.map(({ title }) => title)"
    :max="MAX_MILESTONES"
    :blank="{ year: '', title: '', text: '' }"
    empty-note="Tulis tahun dan kisah singkat peristiwa yang tercatat dalam sejarah madrasah."
    :disabled="disabled"
    :helpers="helpers"
  >
    <div class="grid gap-3 sm:grid-cols-2">
      <ProfileTextField
        :name="`${row}.year`"
        label="Tahun"
        :max="20"
        :disabled="disabled"
      />
      <ProfileTextField
        :name="`${row}.title`"
        label="Judul"
        :max="60"
        :disabled="disabled"
      />
    </div>
    <ProfileTextField
      :name="`${row}.text`"
      label="Cerita"
      :max="400"
      :rows="3"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
