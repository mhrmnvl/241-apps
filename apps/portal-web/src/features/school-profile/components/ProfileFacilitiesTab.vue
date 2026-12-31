<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { SCHOOL_BUILDINGS } from '../schemas/sitePartFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { exampleFacilities } from '../utils/profileExamples'
import ProfileListEditor from './ProfileListEditor.vue'
import ProfileSelectField from './ProfileSelectField.vue'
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
    path="facilities"
    noun="tempat"
    hint="Tempat yang digambar di peta madrasah. Bangunan tanpa isi tidak digambar. Tampil di halaman Profil."
    :names="values.facilities.map(({ name }) => name)"
    :max="SCHOOL_BUILDINGS.length"
    :blank="{ building: 'MOSQUE', name: '', text: '' }"
    :example="exampleFacilities"
    :disabled="disabled"
    :helpers="helpers"
  >
    <div class="grid gap-3 sm:grid-cols-2">
      <ProfileSelectField
        :name="`${row}.building`"
        label="Bangunan di gambar"
        :options="SCHOOL_BUILDINGS"
        :disabled="disabled"
      />
      <ProfileTextField
        :name="`${row}.name`"
        label="Nama Tempat"
        :max="40"
        :disabled="disabled"
      />
    </div>
    <ProfileTextField
      :name="`${row}.text`"
      label="Penjelasan"
      :max="200"
      :rows="2"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
