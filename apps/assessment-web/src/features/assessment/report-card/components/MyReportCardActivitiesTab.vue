<script setup lang="ts">
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import type {
  ReportCardAchievementDto,
  ReportCardCocurricularDto,
  ReportCardExtracurricularDto,
} from '../types'
import {
  myReportCardAchievementColumns,
  myReportCardCocurricularColumns,
  myReportCardExtracurricularColumns,
} from './myReportCardExtraColumns'

defineProps<{
  extracurriculars: ReportCardExtracurricularDto[]
  cocurriculars: ReportCardCocurricularDto[]
  cocurricularNote?: string | null
  achievements: ReportCardAchievementDto[]
}>()
</script>

<template>
  <div class="space-y-6">
    <section class="space-y-2">
      <h4 class="text-control font-medium">Ekstrakurikuler</h4>
      <DataTable
        mobile="cards"
        :columns="myReportCardExtracurricularColumns"
        :data="extracurriculars"
        item-label="ekstrakurikuler"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty message="Belum ada data ekstrakurikuler." />
        </template>
      </DataTable>
    </section>

    <section class="space-y-2">
      <h4 class="text-control font-medium">Kokurikuler</h4>
      <p
        v-if="cocurricularNote?.trim()"
        class="whitespace-pre-wrap text-control text-muted-foreground"
      >
        {{ cocurricularNote.trim() }}
      </p>
      <DataTable
        mobile="cards"
        :columns="myReportCardCocurricularColumns"
        :data="cocurriculars"
        item-label="kokurikuler"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty message="Belum ada data kokurikuler." />
        </template>
      </DataTable>
    </section>

    <section class="space-y-2">
      <h4 class="text-control font-medium">Prestasi</h4>
      <DataTable
        mobile="cards"
        :columns="myReportCardAchievementColumns"
        :data="achievements"
        item-label="prestasi"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty message="Belum ada data prestasi." />
        </template>
      </DataTable>
    </section>
  </div>
</template>
