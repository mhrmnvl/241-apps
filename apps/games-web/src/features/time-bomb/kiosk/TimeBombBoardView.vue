<script setup lang="ts">
import { computed, ref } from 'vue'
import { Flame } from '@lucide/vue'
import { useFullscreenToggle } from '@/features/mystery-box/composables/useFullscreenToggle'
import EndSessionDialog from '@/features/mystery-box/kiosk/EndSessionDialog.vue'
import PodiumOverlay from '@/features/mystery-box/kiosk/PodiumOverlay.vue'
import ProjectorHeader from '@/features/mystery-box/kiosk/ProjectorHeader.vue'
import TeamScoreboard from '@/features/mystery-box/kiosk/TeamScoreboard.vue'
import { useTimeBombBoard } from '../composables/useTimeBombBoard'
import BombExplosionOverlay from './BombExplosionOverlay.vue'
import BombFusePod from './BombFusePod.vue'
import BombQuestionPanel from './BombQuestionPanel.vue'

const fullscreen = useFullscreenToggle()
const board = useTimeBombBoard()
const endDialogOpen = ref(false)

const isFinalRound = computed(() => {
  const s = board.session.value
  if (!s) return true
  const maxReached =
    s.config.totalRounds !== null && s.currentRound >= s.config.totalRounds
  const outOfQuestions = s.currentQuestionIndex >= s.questions.length
  return maxReached || outOfQuestions
})
</script>

<template>
  <div
    v-if="board.session.value"
    class="kiosk-stage flex h-dvh flex-col overflow-hidden text-white"
  >
    <ProjectorHeader
      game-name="Bom Waktu Kuis"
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
      class="flex min-h-0 flex-1 flex-col items-center gap-4 px-4 pb-5 pt-1 lg:flex-row lg:items-stretch"
    >
      <BombFusePod
        :holder-name="board.activeTeam.value?.name ?? ''"
        :round-number="board.session.value.currentRound"
        :total-rounds="board.session.value.config.totalRounds"
        :seconds-left="board.timer.secondsLeft.value"
        :total-seconds="board.roundFuseTotal.value"
        :secret-fuse="board.session.value.config.secretFuse"
        :running="board.timer.running.value"
        :ticking="board.session.value.phase === 'TICKING'"
        @toggle-timer="
          board.timer.running.value ? board.timer.pause() : board.timer.resume()
        "
      />

      <BombQuestionPanel
        v-if="
          board.session.value.phase === 'TICKING' && board.activeQuestion.value
        "
        :question="board.activeQuestion.value"
        :question-number="board.session.value.currentQuestionIndex + 1"
        :points="board.activePoints.value"
        :revealed="board.session.value.revealed"
        :feedback="board.feedback.value"
        @reveal="board.onRevealAnswer"
        @judge-short="board.onJudgeShort"
        @select-choice="board.onSelectChoice"
      />

      <div
        v-else
        class="flex flex-1 flex-col items-center justify-center gap-6 rounded-3xl border-2 border-amber-400/35 bg-slate-900/80 p-8 text-center shadow-2xl"
      >
        <p
          class="text-sm font-extrabold uppercase tracking-widest text-amber-300"
        >
          Siap Ronde {{ board.session.value.currentRound }}?
        </p>
        <h2 class="font-game text-4xl font-bold text-white sm:text-5xl">
          Jawab Cepat &amp; Oper Bomnya!
        </h2>
        <p class="max-w-lg text-lg text-slate-300">
          Bom dimulai di
          <strong class="text-amber-300">{{
            board.activeTeam.value?.name
          }}</strong>. Jawab benar untuk langsung mengoper bom ke kelompok
          berikutnya sebelum sumbu habis!
        </p>
        <button
          type="button"
          data-testid="start-bomb-round-btn"
          class="arcade-btn font-game inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-rose-500 via-orange-500 to-amber-500 px-10 py-4 text-2xl font-extrabold text-white"
          @click="board.onStartRound"
        >
          <Flame class="size-7" />
          NYALAKAN SUMBU!
        </button>
      </div>
    </main>

    <BombExplosionOverlay
      v-if="board.session.value.phase === 'EXPLODED'"
      :victim-name="board.explodedTeam.value?.name ?? ''"
      :penalty="board.session.value.config.bombPenalty"
      :is-final-round="isFinalRound"
      @proceed="board.onProceedExplosion"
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
