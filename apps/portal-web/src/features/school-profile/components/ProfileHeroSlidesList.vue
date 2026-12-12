<script setup lang="ts">
import { ArrowDown, ArrowUp, Plus, Trash2 } from '@lucide/vue'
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
import type { SchoolProfileFormSlide } from '../types'
import ProfileImageField from './ProfileImageField.vue'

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
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          Foto Hero ({{ slides.length }} dari maks. 10)
        </p>
        <p class="text-xs text-muted-foreground">
          Gunakan foto bawaan madrasah atau unggah foto kegiatan baru.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="disabled || slides.length >= 10"
        @click="helpers.addSlide"
      >
        <Plus
          class="size-4"
          aria-hidden="true"
        />
        Tambah foto hero
      </Button>
    </div>

    <p
      v-if="slides.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Belum ada slide foto hero. Halaman publik menampilkan foto bawaan madrasah
      sampai Anda menambahkan slide.
    </p>

    <Card
      v-for="(slide, index) in slides"
      :key="index"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">
          Slide {{ index + 1 }}: {{ slide.title || 'Belum diberi judul' }}
        </CardTitle>
        <div class="flex shrink-0 items-center gap-1">
          <Button
            type="button"
            variant="outline"
            size="icon"
            :aria-label="`Naikkan slide ${index + 1}`"
            :disabled="disabled || index === 0"
            @click="helpers.moveSlide(index, index - 1)"
          >
            <ArrowUp
              class="size-4"
              aria-hidden="true"
            />
          </Button>
          <Button
            type="button"
            variant="outline"
            size="icon"
            :aria-label="`Turunkan slide ${index + 1}`"
            :disabled="disabled || index === slides.length - 1"
            @click="helpers.moveSlide(index, index + 1)"
          >
            <ArrowDown
              class="size-4"
              aria-hidden="true"
            />
          </Button>
          <Button
            type="button"
            variant="outline"
            size="icon"
            :aria-label="`Hapus slide ${index + 1}`"
            :disabled="disabled"
            @click="helpers.removeSlide(index)"
          >
            <Trash2
              class="size-4"
              aria-hidden="true"
            />
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-3"
      >
        <ProfileImageField
          :file-id="slide.fileId"
          :built-in-src="slide.builtInSrc"
          :label="`Foto Slide ${index + 1}`"
          allow-built-in
          :uploaded-urls="uploadedUrls"
          :disabled="disabled"
          @update:file-id="helpers.setSlideMedia(index, 'fileId', $event)"
          @update:built-in-src="
            helpers.setSlideMedia(index, 'builtInSrc', $event)
          "
          @uploaded="emit('uploaded', $event)"
        />

        <div class="grid gap-3 sm:grid-cols-2">
          <FloatingField
            v-slot="{ componentField }"
            :name="`hero.slides[${index}].title`"
            label="Judul Foto"
            required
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
            :name="`hero.slides[${index}].alt`"
            label="Teks Alternatif (Aksesibilitas)"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="200"
                :disabled="disabled"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            :name="`hero.slides[${index}].caption`"
            label="Keterangan Singkat"
            class="sm:col-span-2"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="240"
                :disabled="disabled"
              />
            </FormControl>
          </FloatingField>
        </div>
      </CardContent>
    </Card>
  </div>
</template>
