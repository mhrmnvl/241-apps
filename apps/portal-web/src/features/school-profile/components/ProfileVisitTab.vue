<script setup lang="ts">
import { computed } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { WEEKDAYS } from '../schemas/sitePartFormSchemas'
import type { SchoolProfileFormValues } from '../types'
import { exampleVisit } from '../utils/profileExamples'
import ProfileExampleButton from './ProfileExampleButton.vue'
import ProfilePartError from './ProfilePartError.vue'
import ProfileTextField from './ProfileTextField.vue'

const props = defineProps<{
  values: SchoolProfileFormValues
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()

const isStarted = computed(() => {
  const { days, times, maxPeople } = props.values.visit
  return days.length > 0 || times !== '' || maxPeople !== ''
})

function chooseDay(day: number, isOpen: boolean) {
  const { visit } = props.values
  const others = visit.days.filter((item) => item !== day)
  const days = isOpen ? [...others, day].sort((a, b) => a - b) : others
  props.helpers.setPart('visit', { ...visit, days })
}
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <p class="text-xs text-muted-foreground">
        Kapan tamu boleh datang, tampil di halaman Info PPDB. Selama kosong,
        bagian ini tidak tampil di situs.
      </p>
      <div class="flex flex-wrap gap-2">
        <ProfileExampleButton
          :replaces="isStarted ? 'Waktu kunjungan' : null"
          :disabled="disabled"
          @fill="helpers.setPart('visit', exampleVisit())"
        />
        <Button
          type="button"
          variant="outline"
          :disabled="disabled || !isStarted"
          @click="
            helpers.setPart('visit', { days: [], times: '', maxPeople: '' })
          "
        >
          Kosongkan
        </Button>
      </div>
    </div>
    <fieldset class="space-y-2">
      <legend class="text-control font-medium">Hari kunjungan</legend>
      <div class="flex flex-wrap gap-4">
        <label
          v-for="day in WEEKDAYS"
          :key="day"
          class="flex items-center gap-2 text-control"
        >
          <Checkbox
            :model-value="values.visit.days.includes(day)"
            :disabled="disabled"
            @update:model-value="chooseDay(day, $event === true)"
          />
          {{ WEEKDAY_NAMES[day % 7] }}
        </label>
      </div>
      <ProfilePartError name="visit.days" />
    </fieldset>
    <ProfileTextField
      name="visit.times"
      label="Jam, satu per baris, misalnya 08.00"
      :rows="4"
      optional
      :disabled="disabled"
    />
    <ProfileTextField
      name="visit.maxPeople"
      label="Paling banyak berapa orang"
      :max="3"
      optional
      :disabled="disabled"
    />
  </div>
</template>
