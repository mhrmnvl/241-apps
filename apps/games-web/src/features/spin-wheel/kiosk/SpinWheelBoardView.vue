<script setup lang="ts">
import { computed, ref } from 'vue'
import { Crown, Dices } from '@lucide/vue'
import { useFullscreenToggle } from '@/features/mystery-box/composables/useFullscreenToggle'
import EndSessionDialog from '@/features/mystery-box/kiosk/EndSessionDialog.vue'
import PodiumOverlay from '@/features/mystery-box/kiosk/PodiumOverlay.vue'
import ProjectorHeader from '@/features/mystery-box/kiosk/ProjectorHeader.vue'
import QuestionModal from '@/features/mystery-box/kiosk/QuestionModal.vue'
import SurpriseModal from '@/features/mystery-box/kiosk/SurpriseModal.vue'
import TeamScoreboard from '@/features/mystery-box/kiosk/TeamScoreboard.vue'
import { useSpinWheelBoard } from '../composables/useSpinWheelBoard'
import RebutanFooterBar from './RebutanFooterBar.vue'
import WheelCanvas from './WheelCanvas.vue'

const props = defineProps<{
  spinDurationMs?: number
}>()

const fullscreen = useFullscreenToggle()
const board = useSpinWheelBoard(props.spinDurationMs)
const endDialogOpen = ref(false)

const modalBadgeLabel = computed(() => {
  const modal = board.session.value?.activeModal
  if (modal?.kind !== 'QUESTION') return 'Roda Putar'
  if (modal.segmentKind === 'REBUTAN') return 'REBUTAN SEMUA TIM'
  if (modal.multiplier === 3) return 'JACKPOT 3× POIN!'
  if (modal.multiplier === 2) return 'BONUS 2× POIN!'
  return `Soal #${modal.questionIndex + 1}`
})

const isRebutanModal = computed(
  () =>
    board.session.value?.activeModal?.kind === 'QUESTION' &&
    board.session.value.activeModal.segmentKind === 'REBUTAN',
)

const rebutanNeedsTeamPick = computed(() => {
  const modal = board.session.value?.activeModal
  const q = board.activeQuestion.value
  if (modal?.kind !== 'QUESTION' || !q || modal.segmentKind !== 'REBUTAN')
    return false
  if (q.type === 'SHORT_ANSWER') return true
  return modal.resolved && modal.rebutanWinnerPending
})
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      game-name="Roda Putar Soal"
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

    <TeamScoreboard
      :teams="board.session.value.teams"
      :active-team-index="board.session.value.activeTeamIndex"
      @select-team="board.onSelectTeam"
      @adjust-score="board.onAdjustScore"
    />

    <main
      class="flex min-h-0 flex-1 flex-col items-center justify-center gap-6 px-6 pb-6 lg:flex-row lg:gap-12"
    >
      <WheelCanvas
        :segments="board.segments.value"
        :rotation-deg="board.wheel.rotationDeg.value"
        :spinning="board.wheel.spinning.value"
        :pointer-flick="board.wheel.pointerFlick.value"
        :disabled="
          Boolean(board.session.value.activeModal) ||
          board.session.value.phase === 'FINISHED'
        "
        @spin="board.onSpin()"
      />

      <div
        class="flex w-full max-w-md flex-col gap-4 rounded-3xl border border-white/15 bg-slate-900/75 p-6 shadow-2xl backdrop-blur-md"
      >
        <div class="flex items-center justify-between gap-2">
          <span
            class="inline-flex items-center gap-1.5 rounded-full bg-amber-400/20 px-3 py-1 text-xs font-extrabold uppercase tracking-wider text-amber-300"
          >
            <Crown class="size-3.5" />
            Giliran Memutar
          </span>
          <span class="text-xs font-semibold text-slate-400 tabular-nums">
            Putaran ke-{{ board.session.value.spinCount + 1 }}
          </span>
        </div>

        <p class="font-game text-3xl font-bold text-white sm:text-4xl">
          {{ board.activeTeam.value?.name }}
        </p>

        <div
          v-if="board.wheel.landedSegment.value"
          data-testid="wheel-result-banner"
          class="modal-pop rounded-2xl border border-amber-300/40 bg-amber-500/15 px-4 py-3"
        >
          <p class="text-xs font-bold uppercase tracking-wider text-amber-200">
            Hasil Putaran
          </p>
          <p class="font-game text-2xl font-bold text-white">
            {{ board.wheel.landedSegment.value.label }} ·
            {{ board.wheel.landedSegment.value.sublabel }}
          </p>
        </div>

        <button
          type="button"
          data-testid="spin-action-btn"
          :disabled="
            board.wheel.spinning.value ||
            Boolean(board.session.value.activeModal)
          "
          class="arcade-btn font-game inline-flex w-full items-center justify-center gap-2 rounded-2xl bg-gradient-to-b from-amber-300 via-amber-400 to-orange-500 px-6 py-4 text-2xl font-extrabold text-slate-950 disabled:cursor-not-allowed disabled:opacity-50"
          @click="board.onSpin()"
        >
          <Dices class="size-7" />
          {{ board.wheel.spinning.value ? 'Berputar...' : 'PUTAR RODA!' }}
        </button>

        <p class="text-center text-xs text-slate-400">
          Klik tombol di atas atau tengah roda untuk menentukan poin &amp; soal.
        </p>
      </div>
    </main>

    <QuestionModal
      v-if="
        board.session.value.activeModal?.kind === 'QUESTION' &&
        board.activeQuestion.value
      "
      :box-number="board.session.value.activeModal.questionIndex + 1"
      :badge-label="modalBadgeLabel"
      :team-label="
        isRebutanModal
          ? 'Rebutan · Semua Kelompok'
          : `Giliran: ${board.activeTeam.value?.name ?? ''}`
      "
      next-label="Kembali ke Roda"
      :team-name="board.activeTeam.value?.name ?? ''"
      :question="board.activeQuestion.value"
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
    >
      <template
        v-if="rebutanNeedsTeamPick"
        #footer
      >
        <RebutanFooterBar
          :teams="board.session.value.teams"
          :points="board.activePoints.value"
          @pick-team="
            board.activeQuestion.value.type === 'SHORT_ANSWER'
              ? board.onJudgeShort(true, $event)
              : board.onAwardRebutan($event)
          "
          @pick-none="
            board.activeQuestion.value.type === 'SHORT_ANSWER'
              ? board.onJudgeShort(false)
              : board.onAwardRebutan(null)
          "
        />
      </template>
    </QuestionModal>

    <SurpriseModal
      v-if="board.session.value.activeModal?.kind === 'SURPRISE'"
      :box-number="board.session.value.spinCount + 1"
      badge-label="Roda Putar · Kartu Kejutan"
      :surprise-kind="board.session.value.activeModal.surpriseKind"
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
