<script setup lang="ts">
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createPageColumns } from '../components/pageColumns'
import { usePageMutations, usePagesListQuery } from '../composables/usePages'
import type { PortalPage } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const pagesQuery = usePagesListQuery()
const { publishMutation, unpublishMutation, deleteMutation } =
  usePageMutations()

const items = computed(() => pagesQuery.data.value ?? [])
const canCreate = computed(() => can('portal-pages.create'))

async function handlePublish(page: PortalPage) {
  try {
    await publishMutation.mutateAsync({
      id: page.id,
      body: { version: page.version },
    })
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal menerbitkan halaman.'))
  }
}

const columns = computed(() =>
  createPageColumns({
    canUpdate: can('portal-pages.update'),
    canPublish: can('portal-pages.publish'),
    canDelete: can('portal-pages.delete'),
    onEdit: (page: PortalPage) =>
      void router.push({ name: 'admin-page-edit', params: { id: page.id } }),
    onPublish: (page: PortalPage) => void handlePublish(page),
    onUnpublish: (page: PortalPage) =>
      unpublishMutation.mutate({
        id: page.id,
        body: { version: page.version },
      }),
    onDelete: (page: PortalPage) => deleteMutation.mutateAsync(page.id),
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
        <CardTitle size="lg">Halaman</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          @click="void router.push({ name: 'admin-page-new' })"
        >
          <Plus aria-hidden="true" />
          Halaman Baru
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="pagesQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat halaman</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar halaman.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void pagesQuery.refetch()"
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
          :is-loading="pagesQuery.isPending.value"
          hide-pagination
          hide-per-page
          item-label="halaman"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada halaman statis." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
