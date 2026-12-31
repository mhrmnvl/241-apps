<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { PILLAR_COUNT } from '../schemas/sitePartFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { examplePillars } from '../utils/profileExamples'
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
    path="pillars"
    noun="gerbang"
    hint="Tepat tiga gerbang, dari yang paling luar di logo sampai yang paling dalam. Tampil di Beranda."
    :names="values.pillars.map(({ title }) => title)"
    :max="PILLAR_COUNT"
    :blank="{ title: '', text: '' }"
    :example="examplePillars"
    :disabled="disabled"
    :helpers="helpers"
    empty-note="Selama kosong, situs memakai teks yang sudah ada."
  >
    <ProfileTextField
      :name="`${row}.title`"
      label="Judul"
      :max="40"
      :disabled="disabled"
    />
    <ProfileTextField
      :name="`${row}.text`"
      label="Penjelasan"
      :max="250"
      :rows="3"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
