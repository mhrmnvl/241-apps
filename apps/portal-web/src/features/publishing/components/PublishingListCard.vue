<script
  setup
  lang="ts"
  generic="Item extends PublishableItem, Body extends object"
>
import { Plus, Trash2 } from '@lucide/vue'
import { useRouter } from 'vue-router'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { PUBLISH_STATUS_LABELS } from '@/shared/publishStatus'
import type { usePublishingList } from '../composables/usePublishingList'
import type { PublishableItem } from '../types'

const props = defineProps<{
  title: string
  list: ReturnType<typeof usePublishingList<Item, Body>>
}>()

const router = useRouter()
const {
  feature,
  page,
  pageSize,
  status,
  includeDeleted,
  query,
  columns,
  items,
  total,
  canCreate,
} = props.list
const itemLabel = feature.noun.toLowerCase()

const STATUS_OPTIONS = [
  { value: '', label: 'Semua status' },
  { value: 'DRAFT', label: PUBLISH_STATUS_LABELS.DRAFT },
  { value: 'SCHEDULED', label: PUBLISH_STATUS_LABELS.SCHEDULED },
  { value: 'PUBLISHED', label: PUBLISH_STATUS_LABELS.PUBLISHED },
  { value: 'ARCHIVED', label: PUBLISH_STATUS_LABELS.ARCHIVED },
] as const

function toggleTrash() {
  includeDeleted.value = !includeDeleted.value
  page.value = 1
}

function resize(size: number) {
  page.value = 1
  pageSize.value = size
}
</script>

<template>
  <PageCard :title="title">
    <template #actions>
      <div class="flex items-center gap-2">
        <Button
          type="button"
          :variant="includeDeleted ? 'default' : 'outline'"
          :aria-pressed="includeDeleted"
          size="sm"
          @click="toggleTrash"
        >
          <Trash2 aria-hidden="true" />
          Tempat sampah
        </Button>
        <Button
          v-if="canCreate"
          type="button"
          @click="void router.push({ name: feature.newRoute })"
        >
          <Plus aria-hidden="true" />
          {{ feature.noun }} Baru
        </Button>
      </div>
    </template>

    <ServiceUnavailable
      v-if="query.isError.value"
      :subject="title"
      :message="`Terjadi kesalahan saat mengambil daftar ${itemLabel}.`"
      :retry="() => void query.refetch()"
      :is-retrying="query.isFetching.value"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="query.isPending.value"
      :total-items="total"
      :page="page"
      :page-size="pageSize"
      :item-label="itemLabel"
      @update:page="page = $event"
      @update:page-size="resize"
    >
      <template #filters>
        <slot name="filters" />
        <SelectFilter
          v-model="status"
          label="Status"
          :options="STATUS_OPTIONS"
          @update:model-value="page = 1"
        />
      </template>
      <template #empty>
        <DataTableEmpty :message="`Belum ada ${itemLabel}.`" />
      </template>
    </DataTable>
  </PageCard>
</template>
