<script setup lang="ts">
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import BlankBonusDialog from '../components/BlankBonusDialog.vue'
import GradeItemDialog from '../components/GradeItemDialog.vue'
import GradingDetailSummary from '../components/GradingDetailSummary.vue'
import { useGradingDetail } from '../composables/useGradingDetail'

const FILTER_OPTIONS = [
  { value: 'ALL', label: 'Semua soal' },
  { value: 'WAITING', label: 'Perlu dinilai' },
]

const {
  router,
  sessionId,
  sessionsLocation,
  detail,
  loading,
  error,
  studentLabel,
  finished,
  hasGradePermission,
  canGrade,
  waiting,
  blankObjective,
  bonusOpen,
  filter,
  openId,
  shown,
  opened,
  columns,
  load,
  onGraded,
} = useGradingDetail()
</script>

<template>
  <PageCard
    :title="studentLabel"
    back-label="Kembali ke Daftar Siswa"
    @back="router.push(sessionsLocation)"
  >
    <template #actions>
      <Button
        v-if="canGrade && blankObjective.length > 0"
        variant="outline"
        @click="bonusOpen = true"
      >
        Beri Poin Soal Kosong
      </Button>
    </template>

    <p v-if="loading">Memuat…</p>
    <ServiceUnavailable
      v-else-if="error"
      :message="error"
      :retry="load"
    />
    <template v-else-if="detail">
      <p v-if="detail.items.length === 0">Ujian ini tidak punya soal.</p>
      <p
        v-if="!finished"
        class="shrink-0 rounded-md border p-3"
      >
        Siswa ini masih mengerjakan. Jawaban bisa dinilai setelah ujian selesai.
      </p>
      <p
        v-else-if="!hasGradePermission"
        class="shrink-0 rounded-md border p-3"
      >
        Anda hanya bisa melihat jawaban; menilai butuh izin penilaian.
      </p>
      <GradingDetailSummary
        v-if="detail.items.length > 0"
        :detail="detail"
        :waiting="waiting"
      />
      <DataTable
        v-if="detail.items.length > 0"
        mobile="cards"
        hide-pagination
        hide-per-page
        :columns="columns"
        :data="shown"
        :total-items="shown.length"
        item-label="soal"
        @row-click="(item) => (openId = item.questionId)"
      >
        <template #filters>
          <SelectFilter
            v-model="filter"
            label="Tampilkan"
            :options="FILTER_OPTIONS"
          />
        </template>
        <template #empty>
          <DataTableEmpty message="Tidak ada soal yang perlu dinilai." />
        </template>
      </DataTable>
    </template>

    <template #dialogs>
      <BlankBonusDialog
        v-model:open="bonusOpen"
        :session-id="detail?.session.sessionId ?? sessionId"
        :items="blankObjective"
        @done="load"
      />
      <GradeItemDialog
        :open="opened !== null"
        :session-id="detail?.session.sessionId ?? sessionId"
        :item="opened"
        :can-grade="canGrade"
        @update:open="(value: boolean) => value || (openId = null)"
        @graded="onGraded"
      />
    </template>
  </PageCard>
</template>
