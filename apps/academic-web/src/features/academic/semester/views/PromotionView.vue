<script setup lang="ts">
import { Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  defaultPassingScore,
  recommendations,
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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kenaikan Kelas</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-4"
      >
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

        <PromotionStudentTable
          :recommendations="recommendations"
          :is-loading="isLoadingRecommendations"
          :target-classrooms="targetClassrooms"
          :target-academic-year-id="targetAcademicYearId"
          :passing-score="defaultPassingScore"
          @update:decisions="onDecisionsUpdate"
          @update:filter-class="selectedClass = $event"
        />

        <div
          v-if="recommendations.length > 0 && !isLoadingRecommendations"
          class="-mx-4 -mb-4 mt-6 flex flex-col items-center justify-between gap-4 border-t px-4 py-4 sm:flex-row"
        >
          <div class="flex items-center gap-4 text-xs">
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
            class="w-full px-6 font-semibold sm:w-auto"
            :disabled="!canExecute"
            @click="openConfirmDialog"
          >
            <Loader2
              v-if="isPromoting"
              class="size-4 animate-spin"
            />
            Proses Kenaikan
          </Button>
        </div>
      </CardContent>
    </Card>
  </div>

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
