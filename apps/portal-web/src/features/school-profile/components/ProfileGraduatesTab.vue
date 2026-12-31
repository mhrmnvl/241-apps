<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_GRADUATES } from '../schemas/schoolLifeFormSchemas'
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
    path="graduates"
    noun="pilihan"
    hint="Tulis pilihan setelah lulus, minat yang cocok, dan sekolah tujuan alumni yang sudah diketahui."
    :names="values.graduates.map(({ name }) => name)"
    :max="MAX_GRADUATES"
    :blank="{ name: '', interest: '', text: '', schools: '' }"
    :disabled="disabled"
    :helpers="helpers"
  >
    <ProfileTextField
      :name="`${row}.name`"
      label="Nama pilihan"
      :max="60"
      :disabled="disabled"
    />
    <ProfileTextField
      :name="`${row}.interest`"
      label="Minat"
      :max="100"
      :disabled="disabled"
    />
    <ProfileTextField
      :name="`${row}.text`"
      label="Penjelasan"
      :rows="3"
      :max="400"
      :disabled="disabled"
    />
    <ProfileTextField
      :name="`${row}.schools`"
      label="Sekolah tujuan, satu per baris"
      :rows="3"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
