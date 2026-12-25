<script setup lang="ts">
import {
  BackButton,
  DataTable,
  DataTableEmpty,
  SelectFilter,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke Daftar Siswa"
            @click="router.push(sessionsLocation)"
          />
          <CardTitle size="lg">{{ studentLabel }}</CardTitle>
        </div>
        <Button
          v-if="canGrade && blankObjective.length > 0"
          variant="outline"
          @click="bonusOpen = true"
        >
          Beri Poin Soal Kosong
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <p v-if="loading">Memuat…</p>
        <div
          v-else-if="error"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p>{{ error }}</p>
          <Button
            variant="outline"
            @click="load"
          >
            Coba lagi
          </Button>
        </div>
        <template v-else-if="detail">
          <p v-if="detail.items.length === 0">Ujian ini tidak punya soal.</p>
          <p
            v-if="!finished"
            class="shrink-0 rounded-md border p-3"
          >
            Siswa ini masih mengerjakan. Jawaban bisa dinilai setelah ujian
            selesai.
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
      </CardContent>
      <CardFooter plain />
    </Card>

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
  </div>
</template>
