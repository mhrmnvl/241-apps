<script setup lang="ts">
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard
    :title="title"
    back-label="Kembali ke Nilai Offline"
    @back="router.push(OFFLINE_SCORES_PATH)"
  >
    <template #actions>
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
    </template>

    <ServiceUnavailable
      v-if="loadError"
      :message="loadError"
      :retry="() => void entry.load()"
    />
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

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
