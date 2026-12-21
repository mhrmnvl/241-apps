<script setup lang="ts">
import { ref } from 'vue'
import { useFullscreenToggle } from '@/features/mystery-box/composables/useFullscreenToggle'
import EndSessionDialog from '@/features/mystery-box/kiosk/EndSessionDialog.vue'
import PodiumOverlay from '@/features/mystery-box/kiosk/PodiumOverlay.vue'
import ProjectorHeader from '@/features/mystery-box/kiosk/ProjectorHeader.vue'
import QuestionModal from '@/features/mystery-box/kiosk/QuestionModal.vue'
import TeamScoreboard from '@/features/mystery-box/kiosk/TeamScoreboard.vue'
import { useBingoBoard } from '../composables/useBingoBoard'
import BingoGrid from './BingoGrid.vue'

const fullscreen = useFullscreenToggle()
const board = useBingoBoard()
const endDialogOpen = ref(false)
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      game-name="Bingo Strategi"
      unit-label="petak"
      :pack-title="board.session.value.config.packTitle"
      :remaining-boxes="board.remainingCells.value"
      :total-boxes="board.session.value.cells.length"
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

    <BingoGrid
      :cells="board.session.value.cells"
      :grid-size="board.session.value.config.gridSize"
      :teams="board.session.value.teams"
      :winning-indices="board.winningIndices.value"
      @open-cell="board.onOpenCell"
    />

    <QuestionModal
      v-if="board.session.value.activeModal && board.activeCell.value"
      :box-number="board.activeCell.value.number"
      :badge-label="`Petak #${board.activeCell.value.number}`"
      next-label="Kembali ke Papan Bingo"
      :team-name="board.activeTeam.value?.name ?? ''"
      :question="board.activeCell.value.question"
      :points="100"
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
      :pack-title="board.session.value.config.packTitle"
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
