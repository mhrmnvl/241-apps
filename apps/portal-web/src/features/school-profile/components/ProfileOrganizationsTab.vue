<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_ORGANIZATIONS } from '../schemas/schoolLifeFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { exampleOrganizations } from '../utils/profileExamples'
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
    path="organizations"
    noun="wadah"
    hint="Organisasi siswa, komite, dan ikatan alumni. Tampil di halaman Kegiatan."
    :names="values.organizations.map(({ name }) => name)"
    :max="MAX_ORGANIZATIONS"
    :blank="{ name: '', text: '' }"
    :example="exampleOrganizations"
    :disabled="disabled"
    :helpers="helpers"
  >
    <ProfileTextField
      :name="`${row}.name`"
      label="Nama Wadah"
      :max="60"
      :disabled="disabled"
    />
    <ProfileTextField
      :name="`${row}.text`"
      label="Penjelasan"
      :max="500"
      :rows="3"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
