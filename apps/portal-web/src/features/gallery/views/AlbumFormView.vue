<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton, DatePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { MediaLibraryDialog } from '@/features/media'
import AlbumPhotoGrid from '../components/AlbumPhotoGrid.vue'
import { useAlbumForm } from '../composables/useAlbumForm'
import type { GalleryPhotoAdmin } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const canPublish = computed(() => can('portal-albums.publish'))

const {
  isEdit,
  status,
  photos,
  conflictDetected,
  missingPhotosWarning,
  libraryOpen,
  detailQuery,
  setFieldValue,
  busy,
  persistAlbum,
  openAddPhoto,
  handleSelectPhoto,
  handleSaveCaption,
  handleMovePhoto,
  handleRemovePhoto,
  handlePublish,
  handleUnpublish,
} = useAlbumForm()

function onSaveCaption(
  photo: GalleryPhotoAdmin,
  caption: string,
  rollback: () => void,
) {
  void handleSaveCaption(photo, caption, rollback)
}
</script>

<template>
  <div class="mx-auto w-full max-w-4xl space-y-4">
    <div class="flex items-center gap-3">
      <BackButton
        label="Kembali"
        @click="void router.push({ name: 'admin-gallery' })"
      />
      <h1 class="text-xl font-semibold">
        {{ isEdit ? 'Ubah Album' : 'Album Baru' }}
      </h1>
    </div>

    <Alert
      v-if="conflictDetected"
      variant="destructive"
      role="alert"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Konflik pembaruan</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Album ini baru saja diubah pengguna lain.</span>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="() => void detailQuery.refetch()"
        >
          Muat ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Alert
      v-if="missingPhotosWarning"
      variant="destructive"
      role="alert"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Album belum bisa diterbitkan</AlertTitle>
      <AlertDescription>
        Minimal satu foto wajib ditambahkan sebelum album diterbitkan.
      </AlertDescription>
    </Alert>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Detail Album</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4 px-4 py-4">
        <FloatingField
          v-slot="{ componentField }"
          name="title"
          label="Judul Album"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              name="title"
              placeholder="mis. Dokumentasi Mabit Santri 2026"
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ componentField }"
          name="eventDate"
          label="Tanggal Kegiatan"
          required
        >
          <FormControl>
            <DatePicker
              :model-value="String(componentField.modelValue ?? '')"
              placeholder="Pilih tanggal kegiatan"
              @update:model-value="
                setFieldValue('eventDate', String($event ?? ''))
              "
            />
          </FormControl>
        </FloatingField>

        <FloatingField
          v-slot="{ componentField }"
          name="description"
          label="Deskripsi (opsional)"
        >
          <FormControl>
            <Textarea
              v-bind="componentField"
              rows="3"
              placeholder="Ringkasan singkat kegiatan dalam album ini"
            />
          </FormControl>
        </FloatingField>

        <AlbumPhotoGrid
          :photos="photos"
          :is-published="status === 'PUBLISHED'"
          :busy="busy"
          @add-click="void openAddPhoto()"
          @move="(photoId, delta) => void handleMovePhoto(photoId, delta)"
          @save-caption="onSaveCaption"
          @remove="(photoId) => void handleRemovePhoto(photoId)"
        />

        <div class="flex flex-wrap gap-2">
          <Button
            type="button"
            variant="outline"
            :disabled="busy"
            @click="void persistAlbum()"
          >
            Simpan draf
          </Button>
          <Button
            v-if="canPublish"
            type="button"
            :disabled="busy || photos.length === 0"
            @click="void handlePublish()"
          >
            Terbitkan
          </Button>
          <Button
            v-if="canPublish && isEdit && status === 'PUBLISHED'"
            type="button"
            variant="outline"
            :disabled="busy"
            @click="void handleUnpublish()"
          >
            Tarik ke draf
          </Button>
        </div>
      </CardContent>
    </Card>

    <MediaLibraryDialog
      v-model:open="libraryOpen"
      with-caption
      @select="(selection) => void handleSelectPhoto(selection)"
    />
  </div>
</template>
