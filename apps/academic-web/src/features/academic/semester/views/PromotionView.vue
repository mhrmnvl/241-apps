<script setup lang="ts">
import { Loader2 } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import PromotionConfirmDialog from '../components/PromotionConfirmDialog.vue'
import PromotionResultDialog from '../components/PromotionResultDialog.vue'
import PromotionStudentTable from '../components/PromotionStudentTable.vue'
import PromotionYearHeader from '../components/PromotionYearHeader.vue'
import { usePromotionWorkflow } from '../composables/usePromotionWorkflow'

const {
  academicYears,
  availableTargetYears,
  sourceAcademicYearId,
  targetAcademicYearId,
  selectedSourceYear,
  selectedTargetYear,
  isChoosingYears,
  selectedClass,
  tableRevision,
  defaultPassingScore,
  recommendations,
  recommendationsError,
  refetchRecommendations,
  excludedGraduatingCount,
  targetClassrooms,
  studentsWithoutTargetCount,
  canCopyClassrooms,
  isLoadingRecommendations,
  isCopyingClassrooms,
  isPreviewing,
  isPromoting,
  summaryStats,
  canExecute,
  previewRows,
  promotionPreview,
  promotionResult,
  showConfirmDialog,
  showResultDialog,
  onDecisionsUpdate,
  copyClassroomsForward,
  openConfirmDialog,
  executePromotion,
  handleDone,
} = usePromotionWorkflow()
</script>

<template>
  <PageCard title="Kenaikan Kelas">
    <PromotionYearHeader
      v-model:source-academic-year-id="sourceAcademicYearId"
      v-model:target-academic-year-id="targetAcademicYearId"
      v-model:is-choosing-years="isChoosingYears"
      :academic-years="academicYears"
      :available-target-years="availableTargetYears"
      :selected-source-year="selectedSourceYear"
      :selected-target-year="selectedTargetYear"
      :is-loading-recommendations="isLoadingRecommendations"
      :students-without-target-count="studentsWithoutTargetCount"
      :excluded-graduating-count="excludedGraduatingCount"
      :can-copy-classrooms="canCopyClassrooms"
      :is-copying-classrooms="isCopyingClassrooms"
      @copy-classrooms="copyClassroomsForward"
    />

    <ServiceUnavailable
      v-if="recommendationsError"
      subject="Rekomendasi kenaikan kelas"
      :message="recommendationsError"
      :retry="() => void refetchRecommendations()"
      :is-retrying="isLoadingRecommendations"
    />

    <PromotionStudentTable
      v-else
      :key="tableRevision"
      :recommendations="recommendations"
      :is-loading="isLoadingRecommendations"
      :target-classrooms="targetClassrooms"
      :target-academic-year-id="targetAcademicYearId"
      :passing-score="defaultPassingScore"
      @update:decisions="onDecisionsUpdate"
      @update:filter-class="selectedClass = $event"
    />

    <template
      v-if="recommendations.length > 0 && !isLoadingRecommendations"
      #footer
    >
      <div class="flex flex-wrap items-center gap-4 text-xs sm:mr-auto">
        <div class="flex items-center gap-1.5">
          <div class="size-2.5 rounded-full bg-success" />
          <span class="text-muted-foreground">
            Naik Kelas:
            <strong class="text-foreground">
              {{ summaryStats.approved }}
            </strong>
          </span>
        </div>
        <div class="flex items-center gap-1.5">
          <div class="size-2.5 rounded-full bg-warning" />
          <span class="text-muted-foreground">
            Tinggal Kelas:
            <strong class="text-foreground">
              {{ summaryStats.declined }}
            </strong>
          </span>
        </div>
        <div class="text-muted-foreground">
          Total:
          <strong class="text-foreground">{{ summaryStats.total }}</strong>
          Siswa
        </div>
      </div>

      <Button
        type="button"
        class="shrink-0"
        :disabled="!canExecute"
        @click="openConfirmDialog"
      >
        <Loader2
          v-if="isPromoting"
          class="size-4 animate-spin"
        />
        Proses Kenaikan
      </Button>
    </template>

    <template #dialogs>
      <PromotionConfirmDialog
        v-model:open="showConfirmDialog"
        :is-previewing="isPreviewing"
        :is-promoting="isPromoting"
        :preview-rows="previewRows"
        :promotion-preview="promotionPreview"
        :summary-stats="summaryStats"
        @execute="executePromotion"
      />

      <PromotionResultDialog
        v-model:open="showResultDialog"
        :result="promotionResult"
        @done="handleDone"
      />
    </template>
  </PageCard>
</template>
