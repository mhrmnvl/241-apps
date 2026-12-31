<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { PublishingListCard, usePublishingList } from '@/features/publishing'
import { workApi } from '../api/workApi'
import { workColumns } from '../components/workColumns'
import { WORK_KIND_OPTIONS, WORK_KINDS } from '../kinds'
import { workFeature } from '../workFeature'

const KIND_FILTER = [
  { value: '', label: 'Semua jenis' },
  ...WORK_KIND_OPTIONS,
] as const

const kind = useQueryState('kind', queryEnum(['', ...WORK_KINDS], ''))
const list = usePublishingList({
  feature: workFeature,
  columns: workColumns,
  describe: ({ title }) => `karya "${title}"`,
  load: (query) => workApi.list({ ...query, kind: kind.value || undefined }),
  filterKey: () => kind.value,
})
</script>

<template>
  <PublishingListCard
    title="Mading Siswa"
    :list="list"
  >
    <template #filters>
      <SelectFilter
        v-model="kind"
        label="Jenis"
        :options="KIND_FILTER"
        @update:model-value="list.page.value = 1"
      />
    </template>
  </PublishingListCard>
</template>
