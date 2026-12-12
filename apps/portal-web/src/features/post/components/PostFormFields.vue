<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { PostCategory } from '@/features/taxonomy'
import CoverImagePicker from './CoverImagePicker.vue'
import RichTextEditor from './RichTextEditor.vue'

defineProps<{
  activeCategories: PostCategory[]
  coverFileId: string | null
  coverAltText: string
  coverImageUrl: string | null
  isPublished: boolean
  body: string
}>()

const emit = defineEmits<{
  'update:categoryId': [value: string]
  'update:coverFileId': [value: string | null]
  'update:coverAltText': [value: string]
  'update:body': [value: string]
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="title"
    label="Judul"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        name="title"
        placeholder="mis. Juara 1 Olimpiade Matematika Tingkat Kabupaten"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="summary"
    label="Ringkasan"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="2"
        placeholder="Ringkasan singkat yang tampil di daftar dan pratinjau tautan"
      />
    </FormControl>
  </FloatingField>

  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ componentField }"
      name="categoryId"
      label="Kategori"
    >
      <FormControl>
        <Select
          :model-value="String(componentField.modelValue ?? '')"
          @update:model-value="
            emit(
              'update:categoryId',
              $event === '__none__' ? '' : String($event),
            )
          "
        >
          <SelectTrigger>
            <SelectValue placeholder="Pilih kategori" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="__none__">Tanpa kategori</SelectItem>
            <SelectItem
              v-for="cat in activeCategories"
              :key="cat.id"
              :value="cat.id"
            >
              {{ cat.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="tagsText"
      label="Tag (pisahkan dengan koma)"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          placeholder="mis. prestasi, olimpiade, tahfidz"
        />
      </FormControl>
    </FloatingField>
  </div>

  <CoverImagePicker
    :file-id="coverFileId"
    :alt-text="coverAltText"
    :preview-url="coverImageUrl"
    :is-published="isPublished"
    @update:file-id="emit('update:coverFileId', $event)"
    @update:alt-text="emit('update:coverAltText', $event)"
  />

  <div class="space-y-1.5">
    <Label>Isi Konten</Label>
    <RichTextEditor
      :model-value="body"
      @update:model-value="emit('update:body', $event)"
    />
  </div>
</template>
