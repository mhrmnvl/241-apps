<script setup lang="ts">
import {
  FloatingField,
  FormControl,
  FormDescription,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { CoverImagePicker } from '@/features/post'
import { KindField, PublishingFormCard } from '@/features/publishing'
import { useWorkForm } from '../composables/useWorkForm'
import { WORK_KIND_OPTIONS } from '../kinds'

const { form, state } = useWorkForm()
const { errors, setFieldValue, values } = form
</script>

<template>
  <PublishingFormCard :state="state">
    <KindField :options="WORK_KIND_OPTIONS" />
    <FloatingField
      v-slot="{ componentField }"
      name="title"
      label="Judul"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="200"
          placeholder="mis. Hujan di Halaman Madrasah"
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="body"
      label="Teks Karya"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="10"
          maxlength="6000"
          placeholder="Tulis puisi, cerita, atau penjelasan karya"
        />
      </FormControl>
      <FormDescription>
        Isi teks, gambar, atau keduanya. Pisahkan paragraf dengan baris kosong.
      </FormDescription>
    </FloatingField>
    <CoverImagePicker
      :file-id="values.imageFileId"
      :alt-text="values.imageAltText"
      label="Gambar Karya"
      alt-hint="Dibaca pembaca layar dan tampil saat gambar gagal dimuat."
      :alt-error="errors.imageAltText"
      @update:file-id="setFieldValue('imageFileId', $event)"
      @update:alt-text="setFieldValue('imageAltText', $event)"
    />
    <FloatingField
      v-slot="{ componentField }"
      name="studentName"
      label="Nama Siswa"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="100"
          placeholder="mis. Rafi"
        />
      </FormControl>
      <FormDescription>
        Cukup nama depan dan kelas. Pastikan orang tua sudah mengizinkan.
      </FormDescription>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="className"
      label="Kelas"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="50"
          placeholder="mis. VIII-A"
        />
      </FormControl>
    </FloatingField>
  </PublishingFormCard>
</template>
