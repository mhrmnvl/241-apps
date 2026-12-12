<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import ProfileImageField from './ProfileImageField.vue'

defineProps<{
  principalPhotoFileId: string | null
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
    <ProfileImageField
      :file-id="principalPhotoFileId"
      label="Foto Kepala Madrasah (Opsional)"
      optional
      :uploaded-urls="uploadedUrls"
      :disabled="disabled"
      @update:file-id="helpers.setPrincipalPhoto($event)"
      @uploaded="emit('uploaded', $event)"
    />

    <div class="grid gap-4 sm:grid-cols-2">
      <FloatingField
        v-slot="{ componentField }"
        name="about.principalGreetingTitle"
        label="Judul Sambutan"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="120"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="about.serviceHours"
        label="Jam Layanan Madrasah"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            maxlength="300"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="about.principalGreetingBody"
        label="Isi Sambutan Kepala Madrasah"
        class="sm:col-span-2"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="5"
            maxlength="4000"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="about.history"
        label="Sejarah Madrasah"
        class="sm:col-span-2"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="5"
            maxlength="5000"
            :disabled="disabled"
          />
        </FormControl>
      </FloatingField>
    </div>
  </div>
</template>
