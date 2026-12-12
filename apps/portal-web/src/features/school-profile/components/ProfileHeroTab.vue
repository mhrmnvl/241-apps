<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type { SchoolProfileFormSlide } from '../types'
import ProfileHeroSlidesList from './ProfileHeroSlidesList.vue'

defineProps<{
  slides: readonly SchoolProfileFormSlide[]
  disabled: boolean
  uploadedUrls: Record<string, string>
  helpers: ProfileArrayHelpers
}>()

const emit = defineEmits<{
  uploaded: [payload: { id: string; url: string }]
}>()
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2">
      <FloatingField
        v-slot="{ componentField }"
        name="hero.headline"
        label="Judul Utama Hero"
        required
        class="sm:col-span-2"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="160"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="hero.description"
        label="Deskripsi Hero"
        required
        class="sm:col-span-2"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="3"
            maxlength="400"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="hero.primaryCtaLabel"
        label="Label Tombol Utama"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="60"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="hero.primaryCtaUrl"
        label="URL Tombol Utama"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="300"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>

    <ProfileHeroSlidesList
      :slides="slides"
      :disabled="disabled"
      :uploaded-urls="uploadedUrls"
      :helpers="helpers"
      @uploaded="emit('uploaded', $event)"
    />
  </div>
</template>
