<script setup lang="ts">
import { ref } from 'vue'
import { useFullscreenToggle } from '@/features/mystery-box/composables/useFullscreenToggle'
import EndSessionDialog from '@/features/mystery-box/kiosk/EndSessionDialog.vue'
import PodiumOverlay from '@/features/mystery-box/kiosk/PodiumOverlay.vue'
import ProjectorHeader from '@/features/mystery-box/kiosk/ProjectorHeader.vue'
import { useRocketRaceBoard } from '../composables/useRocketRaceBoard'
import RocketQuestionCard from './RocketQuestionCard.vue'
import RocketTrackArena from './RocketTrackArena.vue'

const fullscreen = useFullscreenToggle()
const board = useRocketRaceBoard()
const endDialogOpen = ref(false)
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      game-name="Balap Roket Kuis"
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

    <RocketTrackArena
      :teams="board.session.value.teams"
      :active-team-index="board.session.value.activeTeamIndex"
      :target-steps="board.session.value.config.targetSteps"
      :mode="board.session.value.config.mode"
      :turbo-streak="board.session.value.config.turboStreak"
      @select-team="board.onSelectTeam"
      @nudge-step="board.onNudgeStep"
    />

    <RocketQuestionCard
      v-if="board.activeQuestion.value"
      :question="board.activeQuestion.value"
      :question-number="board.session.value.currentQuestionIndex + 1"
      :mode="board.session.value.config.mode"
      :teams="board.session.value.teams"
      :active-team-name="board.activeTeam.value?.name ?? ''"
      :revealed="board.session.value.revealed"
      :selected-choice="board.session.value.selectedChoice"
      :resolved="board.session.value.resolved"
      :rebutan-winner-pending="board.session.value.rebutanWinnerPending"
      :timer-enabled="board.session.value.config.timerSeconds > 0"
      :timer-total-seconds="board.session.value.config.timerSeconds"
      :seconds-left="board.timer.secondsLeft.value"
      :timer-running="board.timer.running.value"
      :timer-expired="board.timer.expired.value"
      @reveal="board.onRevealAnswer"
      @judge-short="board.onJudgeShort"
      @select-choice="board.onSelectChoice"
      @award-rebutan="board.onAwardRebutan"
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
