<script setup lang="ts">
import { ref } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import MyRaporDetailPanel from '../components/MyRaporDetailPanel.vue'
import { createMyRaporColumns } from '../components/raporColumns'
import { useMyRapors } from '../composables/useMyRapors'
import type { ReportCardDto } from '../types'

const { failure, rapors, loading } = useMyRapors()
const selected = ref<ReportCardDto | null>(null)

function openDetail(rapor: ReportCardDto) {
  selected.value = rapor
}

const tableColumns = createMyRaporColumns(openDetail)

useBreadcrumbs(() => [
  { title: 'Hasil Belajar', href: '#' },
  { title: 'Rapor', href: '/my/report-card' },
  ...(selected.value ? [{ title: 'Detail Rapor', href: '#' }] : []),
])
</script>

<template>
  <PageCard
    :title="selected ? 'Detail Rapor' : 'Rapor'"
    :back-label="selected ? 'Kembali ke Rapor' : undefined"
    @back="selected = null"
  >
    <MyRaporDetailPanel
      v-if="selected"
      :rapor="selected"
    />

    <ServiceUnavailable
      v-else-if="failure.isLoadingError.value"
      subject="Daftar rapor"
      message="Terjadi gangguan saat mengambil daftar rapor."
      :retry="failure.refetch"
      :is-retrying="failure.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="rapors"
      :is-loading="loading"
      item-label="rapor"
      hide-pagination
      :row-clickable="() => true"
      @row-click="openDetail"
    >
      <template #empty>
        <DataTableEmpty
          message="Belum ada rapor yang diterbitkan untuk Anda. Rapor akan muncul di sini setelah wali kelas menerbitkannya."
        />
      </template>
    </DataTable>
  </PageCard>
</template>
