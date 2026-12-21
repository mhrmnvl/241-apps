<script setup lang="ts">
import { ref } from 'vue'
import { useFullscreenToggle } from '@/features/mystery-box/composables/useFullscreenToggle'
import EndSessionDialog from '@/features/mystery-box/kiosk/EndSessionDialog.vue'
import PodiumOverlay from '@/features/mystery-box/kiosk/PodiumOverlay.vue'
import ProjectorHeader from '@/features/mystery-box/kiosk/ProjectorHeader.vue'
import { useTugOfWarBoard } from '../composables/useTugOfWarBoard'
import TugQuestionCard from './TugQuestionCard.vue'
import TugRopeArena from './TugRopeArena.vue'

const fullscreen = useFullscreenToggle()
const board = useTugOfWarBoard()
const endDialogOpen = ref(false)
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      game-name="Tarik Tambang Kuis"
      unit-label="soal"
      :pack-title="board.session.value.config.packTitle"
      :remaining-boxes="board.remainingQuestions.value"
      :total-boxes="board.session.value.questions.length"
      :can-undo="board.session.value.undoStack.length > 0"
      :muted="board.muted.value"
      :is-fullscreen="fullscreen.isFullscreen.value"
      @undo="board.onUndo"
      @toggle-mute="board.onToggleMute"
      @toggle-fullscreen="fullscreen.toggle()"
      @end-game="endDialogOpen = true"
    />

    <TugRopeArena
      :left-team-name="board.session.value.config.leftTeamName"
      :right-team-name="board.session.value.config.rightTeamName"
      :rope-position="board.session.value.ropePosition"
      :target-pulls="board.session.value.config.targetPulls"
      :mode="board.session.value.config.mode"
      :active-side="board.session.value.activeSide"
      @nudge="board.onNudgeRope"
    />

    <TugQuestionCard
      v-if="board.activeQuestion.value"
      :question="board.activeQuestion.value"
      :question-number="board.session.value.currentQuestionIndex + 1"
      :mode="board.session.value.config.mode"
      :left-team-name="board.session.value.config.leftTeamName"
      :right-team-name="board.session.value.config.rightTeamName"
      :active-side="board.session.value.activeSide"
      :revealed="board.session.value.revealed"
      :selected-choice="board.session.value.selectedChoice"
      :resolved="board.session.value.resolved"
      :rebutan-pull-pending="board.session.value.rebutanPullPending"
      :timer-enabled="board.session.value.config.timerSeconds > 0"
      :timer-total-seconds="board.session.value.config.timerSeconds"
      :seconds-left="board.timer.secondsLeft.value"
      :timer-running="board.timer.running.value"
      :timer-expired="board.timer.expired.value"
      @reveal="board.onRevealAnswer"
      @award-pull="board.onAwardPull"
      @judge-turn="board.onJudgeTurn"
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
