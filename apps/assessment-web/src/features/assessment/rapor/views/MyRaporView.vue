<script setup lang="ts">
import { ref } from 'vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import RaporDetailDialog from '../components/RaporDetailDialog.vue'
import RaporSummaryBar from '../components/RaporSummaryBar.vue'
import { createMyRaporColumns } from '../components/raporColumns'
import { useMyRapors } from '../composables/useMyRapors'
import type { ReportCardDto } from '../types'

const { rapors, summary, loading } = useMyRapors()
const detailOpen = ref(false)
const selected = ref<ReportCardDto | null>(null)

function openDetail(rapor: ReportCardDto) {
  selected.value = rapor
  detailOpen.value = true
}

const tableColumns = createMyRaporColumns(openDetail)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Rapor Saya</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <RaporSummaryBar :summary="summary" />

        <DataTable
          mobile="cards"
          :columns="tableColumns"
          :data="rapors"
          :is-loading="loading"
          item-label="rapor"
          hide-per-page
          :row-clickable="() => true"
          @row-click="openDetail"
        >
          <template #empty>
            <DataTableEmpty
              message="Belum ada rapor yang diterbitkan untuk Anda. Rapor akan muncul di sini setelah wali kelas menerbitkannya."
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <RaporDetailDialog
      v-model:open="detailOpen"
      :rapor="selected"
      scope="own"
    />
  </div>
</template>
