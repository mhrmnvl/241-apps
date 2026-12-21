<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFullscreenToggle } from '@/features/mystery-box/composables/useFullscreenToggle'
import EndSessionDialog from '@/features/mystery-box/kiosk/EndSessionDialog.vue'
import PodiumOverlay from '@/features/mystery-box/kiosk/PodiumOverlay.vue'
import ProjectorHeader from '@/features/mystery-box/kiosk/ProjectorHeader.vue'
import QuestionModal from '@/features/mystery-box/kiosk/QuestionModal.vue'
import TeamScoreboard from '@/features/mystery-box/kiosk/TeamScoreboard.vue'
import { useJeopardyBoard } from '../composables/useJeopardyBoard'
import JeopardyMatrix from './JeopardyMatrix.vue'

const fullscreen = useFullscreenToggle()
const board = useJeopardyBoard()
const endDialogOpen = ref(false)

const modalBadgeLabel = computed(() => {
  const modal = board.session.value?.activeModal
  const cell = board.activeCell.value
  if (!modal || !cell) return 'Papan Poin'
  if (cell.isDailyDouble) return `2× TARUHAN GANDA · ${modal.columnTitle}`
  return `${modal.columnTitle} · ${cell.points}`
})
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      game-name="Papan Poin"
      unit-label="kotak"
      :pack-title="board.session.value.config.title"
      :remaining-boxes="board.remainingCells.value"
      :total-boxes="board.totalCells.value"
      :can-undo="board.session.value.undoStack.length > 0"
      :muted="board.muted.value"
      :is-fullscreen="fullscreen.isFullscreen.value"
      @undo="board.onUndo"
      @toggle-mute="board.onToggleMute"
      @toggle-fullscreen="fullscreen.toggle()"
      @end-game="endDialogOpen = true"
    />

    <TeamScoreboard
      :teams="board.session.value.teams"
      :active-team-index="board.session.value.activeTeamIndex"
      @select-team="board.onSelectTeam"
      @adjust-score="board.onAdjustScore"
    />

    <JeopardyMatrix
      :columns="board.session.value.columns"
      @open-cell="board.onOpenCell"
    />

    <QuestionModal
      v-if="board.session.value.activeModal && board.activeCell.value"
      :box-number="board.activeCell.value.rowIndex + 1"
      :badge-label="modalBadgeLabel"
      :team-name="board.activeTeam.value?.name ?? ''"
      :question="board.activeCell.value.question"
      :points="board.activePoints.value"
      :revealed="board.session.value.activeModal.revealed"
      :selected-choice="board.session.value.activeModal.selectedChoice"
      :resolved="board.session.value.activeModal.resolved"
      :timer-enabled="board.session.value.config.timerSeconds > 0"
      :timer-total-seconds="board.session.value.config.timerSeconds"
      :seconds-left="board.timer.secondsLeft.value"
      :timer-running="board.timer.running.value"
      :timer-expired="board.timer.expired.value"
      @cancel="board.onCancelModal"
      @reveal-answer="board.onRevealAnswer"
      @judge-short="board.onJudgeShort"
      @select-choice="board.onSelectChoice"
      @close-resolved="board.onCloseResolved"
      @toggle-timer="
        board.timer.running.value ? board.timer.pause() : board.timer.resume()
      "
      @reset-timer="board.timer.reset()"
    />

    <PodiumOverlay
      v-if="board.session.value.phase === 'FINISHED'"
      :pack-title="board.session.value.config.title"
      :rankings="board.rankings.value"
      :can-undo="board.session.value.undoStack.length > 0"
      @undo="board.onUndo"
      @replay="board.onReplay"
      @exit-hub="board.onExitHub"
    />

    <EndSessionDialog
      v-model:open="endDialogOpen"
      @confirm="board.onFinishGame"
    />
  </div>
</template>
