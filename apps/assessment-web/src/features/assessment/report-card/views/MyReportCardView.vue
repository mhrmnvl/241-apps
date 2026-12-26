<script setup lang="ts">
import { ref } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import MyReportCardDetailPanel from '../components/MyReportCardDetailPanel.vue'
import { createMyReportCardColumns } from '../components/reportCardColumns'
import { useMyReportCards } from '../composables/useMyReportCards'
import type { ReportCardDto } from '../types'

const { failure, reportCards, loading } = useMyReportCards()
const selected = ref<ReportCardDto | null>(null)

function openDetail(reportCard: ReportCardDto) {
  selected.value = reportCard
}

const tableColumns = createMyReportCardColumns(openDetail)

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
    <MyReportCardDetailPanel
      v-if="selected"
      :report-card="selected"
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
      :data="reportCards"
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
