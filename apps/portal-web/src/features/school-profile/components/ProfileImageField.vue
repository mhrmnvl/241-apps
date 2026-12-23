<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import { MediaLibraryDialog, type MediaSelection } from '@/features/media'
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { extractFirstFile, validatePortalImage } from '@/shared/api/imageUpload'
import { useProfileMediaUrls } from '../composables/useProfileMediaUrls'
import { useSchoolProfileMutations } from '../composables/useSchoolProfileAdmin'
import { BUILT_IN_HERO_OPTIONS } from '../types'
import ProfileImagePreview from './ProfileImagePreview.vue'

const props = withDefaults(
  defineProps<{
    fileId: string | null
    builtInSrc?: string | null
    label: string
    optional?: boolean
    allowBuiltIn?: boolean
    disabled?: boolean
    uploadedUrls?: Record<string, string>
    errorMessage?: string
  }>(),
  {
    builtInSrc: null,
    optional: false,
    allowBuiltIn: false,
    disabled: false,
    uploadedUrls: () => ({}),
    errorMessage: undefined,
  },
)

const emit = defineEmits<{
  'update:fileId': [value: string | null]
  'update:builtInSrc': [value: string | null]
  uploaded: [payload: { id: string; url: string }]
}>()

const { can } = useRoleGuard()
const canPickLibrary = computed(() => can('portal-posts.read'))
const { uploadImageMutation } = useSchoolProfileMutations()
const {
  rememberUploadedUrl,
  ensureMediaUrl,
  resolveUrl,
  isLoading,
  hasFailed,
} = useProfileMediaUrls()

const inputId = useId()
const fileInput = ref<HTMLInputElement | null>(null)
const libraryOpen = ref(false)
const localError = ref<string | null>(null)

watch(
  () => [props.fileId, props.uploadedUrls] as const,
  ([id, urls]) => {
    if (!id) return
    const known = urls[id]
    if (known) rememberUploadedUrl(id, known)
    else void ensureMediaUrl(id)
  },
  { immediate: true },
)

const previewSrc = computed(() => resolveUrl(props.fileId, props.builtInSrc))
const isLoadingPreview = computed(() => isLoading(props.fileId))
const isPreviewError = computed(() => hasFailed(props.fileId))
const uploading = computed(() => uploadImageMutation.isPending.value)
const shownError = computed(() => localError.value ?? props.errorMessage)

async function onPick(event: Event) {
  const picked = extractFirstFile(event)
  const file = picked && (await compressImage(picked))
  if (!file) return
  const validation = validatePortalImage(file)
  if (validation) {
    localError.value = validation
    return
  }
  localError.value = null
  try {
    const uploaded = await uploadImageMutation.mutateAsync(file)
    rememberUploadedUrl(uploaded.id, uploaded.url)
    emit('uploaded', { id: uploaded.id, url: uploaded.url })
    emit('update:fileId', uploaded.id)
    emit('update:builtInSrc', null)
  } catch (error) {
    localError.value = readServiceError(error, 'Gagal mengunggah gambar')
  }
}

function onBuiltInSelect(value: AcceptableValue) {
  if (typeof value !== 'string' || !value) return
  localError.value = null
  emit('update:fileId', null)
  emit('update:builtInSrc', value)
}

function onLibrarySelect(selection: MediaSelection) {
  localError.value = null
  const preview = selection.previewUrl ?? selection.publicUrl
  rememberUploadedUrl(selection.fileId, preview)
  emit('uploaded', { id: selection.fileId, url: preview })
  emit('update:fileId', selection.fileId)
  emit('update:builtInSrc', null)
}

function clearImage() {
  localError.value = null
  emit('update:fileId', null)
  emit('update:builtInSrc', null)
}
</script>

<template>
  <div class="space-y-2">
    <p class="text-control font-medium">{{ label }}</p>

    <div class="flex flex-wrap items-start gap-3">
      <ProfileImagePreview
        :preview-src="previewSrc"
        :label="label"
        :loading="isLoadingPreview"
        :error="isPreviewError"
      />

      <div class="flex min-w-0 flex-1 flex-col items-start gap-2">
        <label
          :for="inputId"
          class="sr-only"
          >{{ label }}</label
        >
        <input
          :id="inputId"
          ref="fileInput"
          type="file"
          accept="image/jpeg,image/png,image/webp"
          class="sr-only"
          tabindex="-1"
          :disabled="disabled || uploading"
          @change="onPick"
        />

        <div class="flex flex-wrap items-center gap-2">
          <Button
            type="button"
            variant="outline"
            :aria-label="`${uploading ? 'Mengunggah' : previewSrc ? 'Ganti foto' : 'Unggah foto'}: ${label}`"
            :disabled="disabled || uploading"
            @click="fileInput?.click()"
          >
            {{
              uploading
                ? 'Mengunggah…'
                : previewSrc
                  ? 'Ganti foto'
                  : 'Unggah foto'
            }}
          </Button>

          <Button
            v-if="canPickLibrary"
            type="button"
            variant="outline"
            :disabled="disabled || uploading"
            @click="libraryOpen = true"
          >
            Pilih dari Pustaka Media
          </Button>

          <Select
            v-if="allowBuiltIn"
            :model-value="builtInSrc ?? undefined"
            :disabled="disabled || uploading"
            @update:model-value="onBuiltInSelect"
          >
            <SelectTrigger
              aria-label="Pilih foto bawaan"
              class="w-48"
            >
              <SelectValue placeholder="Pakai foto bawaan" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="preset in BUILT_IN_HERO_OPTIONS"
                :key="preset.src"
                :value="preset.src"
              >
                {{ preset.label }}
              </SelectItem>
            </SelectContent>
          </Select>

          <Button
            v-if="optional && (fileId || builtInSrc)"
            type="button"
            variant="ghost"
            :aria-label="`Hapus foto: ${label}`"
            :disabled="disabled || uploading"
            @click="clearImage"
          >
            Hapus foto
          </Button>
        </div>

        <p class="text-xs text-muted-foreground">
          JPG, PNG, atau WebP, maksimal 5 MB.
        </p>
      </div>
    </div>

    <p
      v-if="shownError"
      role="alert"
      class="text-xs text-destructive"
    >
      {{ shownError }}
    </p>

    <MediaLibraryDialog
      v-if="canPickLibrary"
      v-model:open="libraryOpen"
      @select="onLibrarySelect"
    />
  </div>
</template>
