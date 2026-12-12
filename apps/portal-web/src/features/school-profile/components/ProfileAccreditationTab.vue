<script setup lang="ts">
import { computed } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type { SchoolProfileFormValues } from '../types'
import ProfileGravityPillsList from './ProfileGravityPillsList.vue'
import ProfileHighlightsList from './ProfileHighlightsList.vue'

const props = defineProps<{
  values: SchoolProfileFormValues
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()

const hasAccreditation = computed(() =>
  Boolean(
    props.values.about.accreditation.grade ||
    props.values.about.accreditation.certificateNumber ||
    props.values.about.accreditation.year,
  ),
)
</script>

<template>
  <div class="space-y-4">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Akreditasi Madrasah</CardTitle>
        <Button
          v-if="hasAccreditation"
          type="button"
          variant="ghost"
          size="sm"
          :disabled="disabled"
          @click="helpers.clearAccreditation"
        >
          Kosongkan akreditasi
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="grid gap-4 sm:grid-cols-3"
      >
        <FloatingField
          v-slot="{ componentField }"
          name="about.accreditation.grade"
          label="Peringkat (mis. A)"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="20"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ componentField }"
          name="about.accreditation.certificateNumber"
          label="Nomor Sertifikat"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="100"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ componentField }"
          name="about.accreditation.year"
          label="Tahun Penetapan"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              inputmode="numeric"
              maxlength="4"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </CardContent>
    </Card>

    <ProfileHighlightsList
      :highlights="values.highlights"
      :disabled="disabled"
      :helpers="helpers"
    />

    <ProfileGravityPillsList
      :pills="values.gravityPills"
      :disabled="disabled"
      :helpers="helpers"
    />
  </div>
</template>
