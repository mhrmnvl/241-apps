<script setup lang="ts">
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import ExamQuestionCard from '../components/ExamQuestionCard.vue'
import ExamSheetDialogs from '../components/ExamSheetDialogs.vue'
import ExamSheetFooter from '../components/ExamSheetFooter.vue'
import ExamSheetHeader from '../components/ExamSheetHeader.vue'
import QuestionListDialog from '../components/QuestionListDialog.vue'
import QuestionNavPanel from '../components/QuestionNavPanel.vue'
import { useExamSheetPage } from '../composables/useExamSheetPage'

const {
  sessionId,
  wide,
  index,
  showList,
  confirmSubmit,
  confirmLeave,
  doubtful,
  examTitle,
  questions,
  answers,
  loading,
  error,
  remainingLabel,
  sync,
  syncSummaryLabel,
  canSubmit,
  controlsLocked,
  current,
  isLast,
  unanswered,
  submitStats,
  submitting,
  submitError,
  finished,
  notStored,
  gateNotice,
  timeUpOpen,
  timeUpError,
  timeUpStatus,
  submitLabel,
  nextLabel,
  choose,
  toggleMulti,
  toggleDoubtful,
  go,
  goNext,
  statusOf,
  sendTimeUp,
  submitNow,
  leave,
  leaveConfirmed,
} = useExamSheetPage()
</script>

<template>
  <div class="relative flex h-svh flex-col overflow-hidden bg-background">
    <ExamSheetHeader
      :wide="wide"
      :loading="loading"
      :finished="finished"
      :not-stored="notStored"
      :remaining-label="remainingLabel"
      :exam-title="examTitle"
      :has-current="current !== null"
      :error="error"
      @leave="leave"
      @open-list="showList = true"
    >
      <template #loading>
        <div class="space-y-2">
          <Skeleton class="h-28 w-full" />
          <Skeleton class="h-28 w-full" />
        </div>
      </template>

      <div
        class="grid min-h-0 flex-1 md:grid-cols-[minmax(0,1fr)_18rem] md:gap-4"
        :class="wide ? 'gap-2' : 'content-start overflow-y-auto'"
      >
        <ExamQuestionCard
          v-if="current"
          :question="current"
          :answer="answers.get(current.id)"
          :index="index"
          :session-id="sessionId"
          :wide="wide"
          :status-text="statusOf(current)"
          :sync-pending-count="sync.pendingCount"
          :sync-summary-label="syncSummaryLabel"
          :is-doubtful="doubtful.has(current.id)"
          :is-last="isLast"
          :submitting="submitting"
          :controls-locked="controlsLocked"
          :can-submit="canSubmit"
          :next-label="nextLabel"
          @choose="choose(current, $event)"
          @toggle-multi="toggleMulti(current, $event)"
          @toggle-doubtful="toggleDoubtful(current)"
          @prev="go(index - 1)"
          @next="goNext"
        />

        <QuestionNavPanel
          v-if="wide && current"
          class="min-h-0"
          :questions="questions"
          :answers="answers"
          :doubtful="doubtful"
          :current-index="index"
          :remaining-label="remainingLabel"
          :sync-label="syncSummaryLabel"
          :submit-label="submitLabel"
          :submit-disabled="controlsLocked || !canSubmit"
          @go="go"
          @submit="confirmSubmit = true"
        />
      </div>
    </ExamSheetHeader>

    <ExamSheetFooter
      v-if="!wide && !loading && !finished && current"
      :index="index"
      :is-doubtful="doubtful.has(current.id)"
      :is-last="isLast"
      :submitting="submitting"
      :controls-locked="controlsLocked"
      :can-submit="canSubmit"
      :next-label="nextLabel"
      @prev="go(index - 1)"
      @toggle-doubtful="toggleDoubtful(current)"
      @next="goNext"
    />

    <QuestionListDialog
      v-if="!wide"
      v-model:open="showList"
      :questions="questions"
      :answers="answers"
      :doubtful="doubtful"
      :current-index="index"
      :submit-label="submitLabel"
      :submit-disabled="controlsLocked || !canSubmit"
      @go="go"
      @submit="
        () => {
          showList = false
          confirmSubmit = true
        }
      "
    />

    <ExamSheetDialogs
      v-model:confirm-submit="confirmSubmit"
      v-model:confirm-leave="confirmLeave"
      :time-up-open="timeUpOpen"
      :finished="finished"
      :submitting="submitting"
      :submit-stats="submitStats"
      :unanswered="unanswered"
      :gate-notice="gateNotice"
      :submit-error="submitError"
      :time-up-error="timeUpError"
      :time-up-status="timeUpStatus"
      @submit-now="submitNow"
      @leave-confirmed="leaveConfirmed"
      @send-time-up="sendTimeUp"
    />
  </div>
</template>
