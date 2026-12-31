<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_LETTERS } from '../schemas/schoolLifeFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { exampleLetters } from '../utils/profileExamples'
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
    path="letters"
    noun="surat"
    hint="Surat yang bisa diurus di tata usaha dan syaratnya. Tampil di halaman Layanan."
    :names="values.letters.map(({ name }) => name)"
    :max="MAX_LETTERS"
    :blank="{ name: '', needs: '' }"
    :example="exampleLetters"
    :disabled="disabled"
    :helpers="helpers"
  >
    <ProfileTextField
      :name="`${row}.name`"
      label="Nama Surat"
      :max="60"
      :disabled="disabled"
    />
    <ProfileTextField
      :name="`${row}.needs`"
      label="Syarat, satu per baris"
      :rows="4"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
