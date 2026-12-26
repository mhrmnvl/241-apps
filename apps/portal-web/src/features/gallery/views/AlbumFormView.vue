<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DatePicker, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard
    :title="isEdit ? 'Ubah Album' : 'Album Baru'"
    back-label="Kembali ke daftar album"
    @back="void router.push({ name: 'admin-gallery' })"
  >
    <ServiceUnavailable
      v-if="detailQuery.isLoadingError.value"
      subject="Album"
      message="Terjadi gangguan saat mengambil isi album."
      :retry="() => void detailQuery.refetch()"
      :is-retrying="detailQuery.isFetching.value"
    />
    <div
      v-else
      class="mx-auto w-full max-w-4xl space-y-4"
    >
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
            placeholder="mis. Dokumentasi Mabit Siswa 2026"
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
    </div>
    <template
      v-if="!detailQuery.isLoadingError.value"
      #footer
    >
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
    </template>
    <template #dialogs>
      <MediaLibraryDialog
        v-model:open="libraryOpen"
        with-caption
        @select="(selection) => void handleSelectPhoto(selection)"
      />
    </template>
  </PageCard>
</template>
