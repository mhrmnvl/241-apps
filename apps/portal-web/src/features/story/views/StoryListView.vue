<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { PublishingListCard, usePublishingList } from '@/features/publishing'
import { storyApi } from '../api/storyApi'
import { storyColumns } from '../components/storyColumns'
import { STORY_KIND_OPTIONS, STORY_KINDS } from '../kinds'
import { storyFeature } from '../storyFeature'

const KIND_FILTER = [
  { value: '', label: 'Semua jenis' },
  ...STORY_KIND_OPTIONS,
] as const

const kind = useQueryState('kind', queryEnum(['', ...STORY_KINDS], ''))
const list = usePublishingList({
  feature: storyFeature,
  columns: storyColumns,
  describe: ({ name }) => `cerita ${name}`,
  load: (query) => storyApi.list({ ...query, kind: kind.value || undefined }),
  filterKey: () => kind.value,
})
</script>

<template>
  <PublishingListCard
    title="Cerita Warga"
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
