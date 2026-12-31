<script setup lang="ts">
import {
  FloatingField,
  FormControl,
  FormDescription,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { KindField, PublishingFormCard } from '@/features/publishing'
import { useStoryForm } from '../composables/useStoryForm'
import { STORY_KIND_OPTIONS } from '../kinds'

const { state } = useStoryForm()
</script>

<template>
  <PublishingFormCard :state="state">
    <KindField :options="STORY_KIND_OPTIONS" />
    <FloatingField
      v-slot="{ componentField }"
      name="body"
      label="Isi Cerita"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="6"
          maxlength="1000"
          placeholder="mis. Guru di sini sabar menjelaskan sampai saya paham."
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="100"
          placeholder="mis. Aisyah"
        />
      </FormControl>
      <FormDescription>
        Cukup nama depan. Pastikan orang tua sudah mengizinkan.
      </FormDescription>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="detail"
      label="Keterangan"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="100"
          placeholder="mis. Kelas VIII, Orang tua siswa kelas VII, atau Lulus 2015"
        />
      </FormControl>
    </FloatingField>
  </PublishingFormCard>
</template>
