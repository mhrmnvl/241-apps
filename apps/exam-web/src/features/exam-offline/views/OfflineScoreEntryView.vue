<script setup lang="ts">
import { BackButton, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import OfflineScoreHeaderBanners from '../components/OfflineScoreHeaderBanners.vue'
import PublishScoresDialog from '../components/PublishScoresDialog.vue'
import ScoreImportDialog from '../components/ScoreImportDialog.vue'
import { useOfflineEntryPage } from '../composables/useOfflineEntryPage'
import { OFFLINE_SCORES_PATH } from '../types'

const {
  router,
  scheduleId,
  canWrite,
  entry,
  importOpen,
  downloading,
  pasteSummary,
  publishOpen,
  publishing,
  publishMessage,
  publishResult,
  blockingNames,
  missingNames,
  title,
  summary,
  columns,
  openPublish,
  publish,
  download,
} = useOfflineEntryPage()

const {
  rows,
  loading,
  loadError,
  lastError,
  absentSentRows,
  pending,
  blockingRows,
} = entry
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
            label="Kembali ke Nilai Offline"
            @click="router.push(OFFLINE_SCORES_PATH)"
          />
          <CardTitle size="lg">{{ title }}</CardTitle>
        </div>
        <Button
          v-if="canWrite"
          :disabled="
            loading ||
            pending ||
            publishing ||
            loadError !== null ||
            blockingRows.length > 0
          "
          @click="openPublish"
        >
          Kirim ke penilaian
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="loadError"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ loadError }}</p>
          <Button
            variant="outline"
            @click="entry.load()"
          >
            Coba lagi
          </Button>
        </div>
        <template v-else>
          <OfflineScoreHeaderBanners
            :summary="summary"
            :absent-sent-rows="absentSentRows"
            :can-write="canWrite"
            :blocking-count="blockingRows.length"
            :blocking-names="blockingNames"
            :loading="loading"
            :pending="pending"
            :downloading="downloading"
            :paste-summary="pasteSummary"
            :publish-result="publishResult"
            :last-error="lastError"
            @open-import="importOpen = true"
            @download="download"
          />

          <DataTable
            mobile="cards"
            :columns="columns"
            :data="rows"
            :is-loading="loading"
            item-label="siswa"
            hide-pagination
          >
            <template #empty>
              <DataTableEmpty message="Belum ada siswa di kelas ini." />
            </template>
          </DataTable>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ScoreImportDialog
      :open="importOpen"
      :schedule-id="scheduleId"
      @update:open="importOpen = $event"
      @imported="entry.reloadRoster()"
    />

    <PublishScoresDialog
      :open="publishOpen"
      :missing-names="missingNames"
      :message="publishMessage"
      :busy="publishing"
      @update:open="publishOpen = $event"
      @confirm="publish"
    />
  </div>
</template>
