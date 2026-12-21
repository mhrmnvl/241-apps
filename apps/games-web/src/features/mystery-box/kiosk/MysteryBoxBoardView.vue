<script setup lang="ts">
import { ref } from 'vue'
import { useFullscreenToggle } from '../composables/useFullscreenToggle'
import { useMysteryBoxBoard } from '../composables/useMysteryBoxBoard'
import BoxGrid from './BoxGrid.vue'
import EndSessionDialog from './EndSessionDialog.vue'
import PodiumOverlay from './PodiumOverlay.vue'
import ProjectorHeader from './ProjectorHeader.vue'
import QuestionModal from './QuestionModal.vue'
import SurpriseModal from './SurpriseModal.vue'
import TeamScoreboard from './TeamScoreboard.vue'

const fullscreen = useFullscreenToggle()
const board = useMysteryBoxBoard()
const endDialogOpen = ref(false)
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      :pack-title="board.session.value.config.packTitle"
      :remaining-boxes="board.remainingBoxes.value"
      :total-boxes="board.session.value.boxes.length"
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

    <BoxGrid
      :boxes="board.session.value.boxes"
      @open-box="board.onOpenBox"
    />

    <QuestionModal
      v-if="
        board.session.value.activeModal?.kind === 'QUESTION' &&
        board.activeBox.value?.kind === 'QUESTION'
      "
      :box-number="board.activeBox.value.number"
      :team-name="board.activeTeam.value?.name ?? ''"
      :question="board.activeBox.value.question"
      :points="
        board.activeBox.value.question.points ??
        board.session.value.config.basePoints
      "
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

    <SurpriseModal
      v-if="
        board.session.value.activeModal?.kind === 'SURPRISE' &&
        board.activeBox.value?.kind === 'SURPRISE'
      "
      :box-number="board.activeBox.value.number"
      :surprise-kind="board.activeBox.value.surpriseKind"
      :teams="board.session.value.teams"
      :active-team-index="board.session.value.activeTeamIndex"
      :base-points="board.session.value.config.basePoints"
      @apply="board.onApplySurprise"
      @cancel="board.onCancelModal"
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
