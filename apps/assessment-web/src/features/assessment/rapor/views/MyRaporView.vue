<script setup lang="ts">
import { ref } from 'vue'
import { BackButton, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import MyRaporDetailPanel from '../components/MyRaporDetailPanel.vue'
import { createMyRaporColumns } from '../components/raporColumns'
import { useMyRapors } from '../composables/useMyRapors'
import type { ReportCardDto } from '../types'

const { rapors, loading } = useMyRapors()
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="selected"
            label="Kembali ke Rapor"
            @click="selected = null"
          />
          <CardTitle size="lg">
            {{ selected ? 'Detail Rapor' : 'Rapor' }}
          </CardTitle>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <MyRaporDetailPanel
          v-if="selected"
          :rapor="selected"
        />

        <DataTable
          v-else
          mobile="cards"
          :columns="tableColumns"
          :data="rapors"
          :is-loading="loading"
          item-label="rapor"
          hide-pagination
          :page-size="500"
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
  </div>
</template>
