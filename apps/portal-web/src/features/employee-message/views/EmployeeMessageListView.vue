<script setup lang="ts">
import { PublishingListCard, usePublishingList } from '@/features/publishing'
import { employeeMessageApi } from '../api/employeeMessageApi'
import {
  employeeLabel,
  employeeMessageColumns,
} from '../components/employeeMessageColumns'
import { employeeMessageFeature } from '../employeeMessageFeature'

const list = usePublishingList({
  feature: employeeMessageFeature,
  columns: employeeMessageColumns,
  describe: (item) => `pesan ${employeeLabel(item)}`,
  load: (query) => employeeMessageApi.list(query),
})
</script>

<template>
  <PublishingListCard
    title="Pesan Guru"
    :list="list"
  />
</template>
