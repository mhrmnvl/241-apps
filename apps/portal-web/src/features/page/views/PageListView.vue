<script setup lang="ts">
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard title="Halaman">
    <template #actions>
      <Button
        v-if="canCreate"
        type="button"
        @click="void router.push({ name: 'admin-page-new' })"
      >
        <Plus aria-hidden="true" />
        Halaman Baru
      </Button>
    </template>

    <ServiceUnavailable
      v-if="pagesQuery.isError.value"
      subject="Halaman"
      message="Terjadi kesalahan saat mengambil daftar halaman."
      :retry="() => void pagesQuery.refetch()"
      :is-retrying="pagesQuery.isFetching.value"
    />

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
  </PageCard>
</template>
