<script setup lang="ts">
import { computed } from 'vue'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { useDraftMediaPreviews } from '@/features/media'
import { resolvePublicMediaUrl } from '@/shared/api/clients'

const props = defineProps<{
  title: string
  summary: string
  metaTitle: string
  metaDescription: string
  coverFileId: string | null
  isPublished: boolean
}>()

const { resolveMediaPreview } = useDraftMediaPreviews()

const ogTitle = computed(() => props.metaTitle.trim() || props.title.trim())
const ogDescription = computed(
  () => props.metaDescription.trim() || props.summary.trim(),
)
const ogImageUrl = computed(() => {
  if (!props.coverFileId) return null
  if (props.isPublished) {
    return resolvePublicMediaUrl(props.coverFileId, 'preview')
  }
  return resolveMediaPreview(
    props.coverFileId,
    resolvePublicMediaUrl(props.coverFileId, 'preview'),
  )
})
const descriptionTooLong = computed(() => ogDescription.value.length > 160)
</script>

<template>
  <details class="rounded-md border p-4">
    <summary class="cursor-pointer text-sm font-medium">
      Pratinjau tautan &amp; metadata SEO (opsional)
    </summary>

    <div class="mt-4 space-y-4">
      <FloatingField
        v-slot="{ componentField }"
        name="metaTitle"
        label="Judul metadata (opsional)"
      >
        <FormControl>
          <Input
            v-bind="componentField"
            placeholder="Bawaan mengikuti judul konten"
          />
        </FormControl>
      </FloatingField>

      <FloatingField
        v-slot="{ componentField }"
        name="metaDescription"
        label="Deskripsi metadata (opsional)"
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="2"
            placeholder="Bawaan mengikuti ringkasan konten (maks. 160 karakter)"
          />
        </FormControl>
      </FloatingField>

      <p
        v-if="descriptionTooLong"
        class="text-xs text-destructive"
      >
        Deskripsi melebihi 160 karakter dan mungkin terpotong di pratinjau.
      </p>

      <div class="overflow-hidden rounded-md border bg-muted/30">
        <img
          v-if="ogImageUrl"
          :src="ogImageUrl"
          alt="Pratinjau tautan media sosial"
          class="aspect-[1200/630] w-full object-cover"
        />
        <div class="space-y-1 p-3">
          <p class="text-xs text-muted-foreground">mts241.sch.id</p>
          <p class="font-semibold leading-snug">
            {{ ogTitle || 'Judul konten' }}
          </p>
          <p class="line-clamp-2 text-xs text-muted-foreground">
            {{ ogDescription || 'Ringkasan konten akan muncul di sini.' }}
          </p>
        </div>
      </div>
    </div>
  </details>
</template>
