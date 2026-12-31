<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_SUPPORT_WAYS } from '../schemas/sitePartFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { exampleSupportWays } from '../utils/profileExamples'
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
    path="supportWays"
    noun="cara membantu"
    hint="Cara warga ikut membantu, urut sesuai gambarnya: mengajar, buku, kerja sama, lalu infak. Jangan tulis nomor rekening. Tampil di halaman Layanan."
    :names="values.supportWays.map(({ title }) => title)"
    :max="MAX_SUPPORT_WAYS"
    :blank="{ title: '', text: '' }"
    :example="exampleSupportWays"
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
      :max="200"
      :rows="3"
      :disabled="disabled"
    />
  </ProfileListEditor>
</template>
