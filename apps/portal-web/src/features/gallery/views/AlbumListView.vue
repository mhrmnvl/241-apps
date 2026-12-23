<script setup lang="ts">
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createAlbumColumns } from '../components/albumColumns'
import {
  useAlbumsListQuery,
  useGalleryMutations,
} from '../composables/useGallery'
import type { GalleryAlbumListItem } from '../types'

const router = useRouter()
const { can } = useRoleGuard()

const page = useQueryState('page', queryInt(1))
const pageSize = useQueryState('limit', queryPageSize())
const search = useQueryState('search', queryString(''))

const albumsQuery = useAlbumsListQuery(
  computed(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
  })),
)

const { publishMutation, unpublishMutation, deleteMutation } =
  useGalleryMutations()

const items = computed(() => albumsQuery.data.value?.data ?? [])
const total = computed(() => albumsQuery.data.value?.meta.total ?? 0)
const canCreate = computed(() => can('portal-albums.create'))

async function handlePublish(album: GalleryAlbumListItem) {
  try {
    await publishMutation.mutateAsync({
      id: album.id,
      body: { version: album.version },
    })
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal menerbitkan album.'))
  }
}

const columns = computed(() =>
  createAlbumColumns({
    canUpdate: can('portal-albums.update'),
    canPublish: can('portal-albums.publish'),
    canDelete: can('portal-albums.delete'),
    onEdit: (album: GalleryAlbumListItem) =>
      void router.push({
        name: 'admin-album-edit',
        params: { id: album.id },
      }),
    onPublish: (album: GalleryAlbumListItem) => void handlePublish(album),
    onUnpublish: (album: GalleryAlbumListItem) =>
      unpublishMutation.mutate({
        id: album.id,
        body: { version: album.version },
      }),
    onDelete: (album: GalleryAlbumListItem) =>
      deleteMutation.mutateAsync(album.id),
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Galeri</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          @click="void router.push({ name: 'admin-album-new' })"
        >
          <Plus aria-hidden="true" />
          Album Baru
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <SearchInput
          :model-value="search"
          placeholder="Cari album…"
          class="max-w-sm"
          @update:model-value="
            (val) => {
              search = String(val ?? '')
              page = 1
            }
          "
        />

        <Alert
          v-if="albumsQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat galeri</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar album.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void albumsQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="items"
          :is-loading="albumsQuery.isPending.value"
          :total-items="total"
          :page="page"
          :page-size="pageSize"
          item-label="album"
          @update:page="page = $event"
          @update:page-size="
            (size) => {
              page = 1
              pageSize = size
            }
          "
        >
          <template #empty>
            <DataTableEmpty message="Belum ada album galeri." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
