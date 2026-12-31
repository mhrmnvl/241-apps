<script setup lang="ts">
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_DAY_ACTIVITIES } from '../schemas/schoolLifeFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { exampleDayActivities } from '../utils/profileExamples'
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
    path="dayActivities"
    noun="kegiatan"
    hint="Kegiatan dari pukul 05.00 sampai 21.00. Urutannya mengikuti jam setelah disimpan. Tampil di halaman Kegiatan."
    :names="values.dayActivities.map(({ title }) => title)"
    :max="MAX_DAY_ACTIVITIES"
    :blank="{ startTime: '', title: '', text: '' }"
    :example="exampleDayActivities"
    :disabled="disabled"
    :helpers="helpers"
    :can-move="false"
  >
    <div class="grid gap-3 sm:grid-cols-2">
      <ProfileTextField
        :name="`${row}.startTime`"
        label="Jam Mulai"
        type="time"
        :disabled="disabled"
      />
      <ProfileTextField
        :name="`${row}.title`"
        label="Judul"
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
