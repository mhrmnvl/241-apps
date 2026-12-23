<script setup lang="ts">
import { computed } from 'vue'
import { Plus, Trash2 } from '@lucide/vue'
import { useRoute, useRouter } from 'vue-router'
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
  queryBoolean,
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { createPostColumns } from '../components/postColumns'
import { usePostMutations, usePostsListQuery } from '../composables/usePosts'
import {
  POST_TYPE_LABELS,
  normalizePostType,
  type PostAdminSummary,
} from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()

const postType = computed(() => normalizePostType(route.meta.postType))
const heading = computed(() => POST_TYPE_LABELS[postType.value])
const canCreate = computed(() => can('portal-posts.create'))

const page = useQueryState('page', queryInt(1))
const pageSize = useQueryState('limit', queryPageSize())
const search = useQueryState('search', queryString(''))
const includeDeleted = useQueryState('includeDeleted', queryBoolean(false))

const postsQuery = usePostsListQuery(
  computed(() => ({
    type: postType.value,
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    includeDeleted: includeDeleted.value,
  })),
)

const {
  pinMutation,
  unpublishMutation,
  archiveMutation,
  deleteMutation,
  restoreMutation,
} = usePostMutations()

const items = computed(() => postsQuery.data.value?.data ?? [])
const total = computed(() => postsQuery.data.value?.meta.total ?? 0)

const columns = computed(() =>
  createPostColumns({
    canUpdate: can('portal-posts.update'),
    canPublish: can('portal-posts.publish'),
    canDelete: can('portal-posts.delete'),
    onEdit: (post: PostAdminSummary) =>
      void router.push({ name: 'admin-post-edit', params: { id: post.id } }),
    onPin: (post: PostAdminSummary) =>
      pinMutation.mutate({
        id: post.id,
        body: { version: post.version, pinned: !post.pinnedAt },
      }),
    onUnpublish: (post: PostAdminSummary) =>
      unpublishMutation.mutate({
        id: post.id,
        body: { version: post.version },
      }),
    onArchive: (post: PostAdminSummary) =>
      archiveMutation.mutate({
        id: post.id,
        body: { version: post.version },
      }),
    onDelete: (post: PostAdminSummary) => deleteMutation.mutateAsync(post.id),
    onRestore: (post: PostAdminSummary) => restoreMutation.mutate(post.id),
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
        <CardTitle size="lg">{{ heading }}</CardTitle>
        <div class="flex items-center gap-2">
          <Button
            type="button"
            :variant="includeDeleted ? 'default' : 'outline'"
            size="sm"
            @click="
              () => {
                includeDeleted = !includeDeleted
                page = 1
              }
            "
          >
            <Trash2 class="size-4" />
            Tempat sampah
          </Button>
          <Button
            v-if="canCreate"
            type="button"
            @click="
              void router.push({
                name: 'admin-post-new',
                params: { type: postType },
              })
            "
          >
            <Plus aria-hidden="true" />
            Tulis {{ heading }}
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <SearchInput
          :model-value="search"
          placeholder="Cari judul…"
          class="max-w-sm"
          @update:model-value="
            (val) => {
              search = String(val ?? '')
              page = 1
            }
          "
        />

        <Alert
          v-if="postsQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat {{ heading.toLowerCase() }}</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar konten.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void postsQuery.refetch()"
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
          :is-loading="postsQuery.isPending.value"
          :total-items="total"
          :page="page"
          :page-size="pageSize"
          :item-label="heading.toLowerCase()"
          @update:page="page = $event"
          @update:page-size="
            (size) => {
              page = 1
              pageSize = size
            }
          "
        >
          <template #empty>
            <DataTableEmpty
              :message="
                includeDeleted
                  ? 'Tempat sampah kosong.'
                  : `Belum ada ${heading.toLowerCase()}.`
              "
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
