<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Upload } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import {
  extractFirstFile,
  validatePortalAttachment,
  validatePortalImage,
} from '@/shared/api/imageUpload'
import {
  usePortalMediaLibraryQuery,
  useUploadPortalMediaMutation,
} from '../composables/useMedia'
import type { MediaLibraryItem, MediaSelection } from '../types'
import MediaLibraryGrid from './MediaLibraryGrid.vue'

const open = defineModel<boolean>('open', { required: true })

const props = withDefaults(
  defineProps<{
    withCaption?: boolean
    requireAltText?: boolean
    allowPdf?: boolean
  }>(),
  {
    withCaption: false,
    requireAltText: true,
    allowPdf: false,
  },
)

const emit = defineEmits<{ select: [MediaSelection] }>()

const { can } = useRoleGuard()
const canReadLibrary = computed(() => open.value && can('portal-posts.read'))
const canUpload = computed(() => can('files.create'))

const libraryQuery = usePortalMediaLibraryQuery(canReadLibrary)
const uploadMutation = useUploadPortalMediaMutation()

const uploadedItems = ref<MediaLibraryItem[]>([])
const selectedId = ref<string | null>(null)
const altText = ref('')
const caption = ref('')
const fileInput = ref<HTMLInputElement | null>(null)

const items = computed(() => {
  const seen = new Set<string>()
  const merged: MediaLibraryItem[] = []
  for (const item of [
    ...uploadedItems.value,
    ...(libraryQuery.data.value ?? []),
  ]) {
    if (seen.has(item.id)) continue
    seen.add(item.id)
    merged.push(item)
  }
  return merged
})

const selected = computed(
  () => items.value.find((item) => item.id === selectedId.value) ?? null,
)
const canConfirm = computed(
  () =>
    Boolean(selected.value) &&
    (!props.requireAltText || altText.value.trim().length > 0),
)
const acceptTypes = computed(() =>
  props.allowPdf
    ? 'image/jpeg,image/png,image/webp,image/gif,application/pdf'
    : 'image/jpeg,image/png,image/webp,image/gif',
)

watch(open, (isOpen) => {
  if (!isOpen) return
  selectedId.value = null
  altText.value = ''
  caption.value = ''
  if (can('portal-posts.read')) {
    void libraryQuery.refetch()
  }
})

async function handleUpload(event: Event) {
  const picked = extractFirstFile(event)
  const file = picked && (await compressImage(picked))
  if (!file) return

  const validationError = props.allowPdf
    ? validatePortalAttachment(file)
    : validatePortalImage(file)
  if (fileInput.value) fileInput.value.value = ''
  if (validationError) {
    toast.error(validationError)
    return
  }

  try {
    const uploaded = await uploadMutation.mutateAsync(file)
    uploadedItems.value = [uploaded, ...uploadedItems.value]
    selectedId.value = uploaded.id
    toast.success('Berkas diunggah.')
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal mengunggah berkas.'))
  }
}

function confirm() {
  if (!selected.value || !canConfirm.value) return
  emit('select', {
    fileId: selected.value.id,
    originalName: selected.value.originalName,
    mimeType: selected.value.mimeType,
    publicUrl: selected.value.publicUrl,
    previewUrl: selected.value.previewUrl,
    altText: altText.value.trim(),
    ...(props.withCaption && caption.value.trim()
      ? { caption: caption.value.trim() }
      : {}),
  })
  open.value = false
}
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent class="max-w-3xl">
      <DialogHeader standard>
        <DialogTitle>Galeri Media</DialogTitle>
        <DialogDescription>
          Pilih media yang sudah diunggah, atau unggah yang baru. Media publik
          hanya tampil selama dipakai konten yang sudah terbit.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="canUpload"
          class="flex items-center gap-2"
        >
          <Button
            type="button"
            variant="outline"
            size="sm"
            :disabled="uploadMutation.isPending.value"
            @click="fileInput?.click()"
          >
            <Upload class="size-4" />
            {{
              uploadMutation.isPending.value ? 'Mengunggah…' : 'Unggah gambar'
            }}
          </Button>
          <span class="text-xs text-muted-foreground">
            {{
              allowPdf
                ? 'JPG, PNG, WebP, GIF, atau PDF'
                : 'JPG, PNG, WebP, atau GIF'
            }}, maksimal 5 MB
          </span>
        </div>

        <MediaLibraryGrid
          v-model:alt-text="altText"
          v-model:caption="caption"
          :items="items"
          :selected-id="selectedId"
          :has-selected="Boolean(selected)"
          :loading="libraryQuery.isPending.value"
          :can-read-library="canReadLibrary"
          :can-upload="canUpload"
          :with-caption="withCaption"
          :require-alt-text="requireAltText"
          @select="selectedId = $event"
        />
      </DialogBody>

      <input
        ref="fileInput"
        type="file"
        :accept="acceptTypes"
        class="hidden"
        @change="handleUpload"
      />

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!canConfirm"
          @click="confirm"
        >
          Gunakan gambar
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
