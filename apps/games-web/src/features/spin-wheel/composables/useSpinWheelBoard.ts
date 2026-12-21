import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useQuestionTimer } from '@/features/mystery-box/composables/useQuestionTimer'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import type {
  ChoiceKey,
  QuestionItem,
} from '@/features/question-bank/domain/types'
import { createSoundEngine } from '@/shared/audio/sound-engine'
import * as engine from '../domain/engine'
import {
  clearSpinWheelSession,
  loadSpinWheelSession,
  saveSpinWheelSession,
} from '../domain/session-storage'
import type { SpinWheelSession } from '../domain/types'
import { useWheelAnimator } from './useWheelAnimator'

export function useSpinWheelBoard(spinDurationMs?: number) {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<SpinWheelSession | null>(loadSpinWheelSession())

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => sound.play('timeout'),
  })

  const wheel = useWheelAnimator({
    onTick: () => sound.play('tick'),
    spinDurationMs,
  })

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/roda-putar')
      return
    }
    if (
      s.activeModal?.kind === 'QUESTION' &&
      !s.activeModal.resolved &&
      s.config.timerSeconds > 0
    ) {
      timer.start(s.config.timerSeconds)
    }
  })

  onUnmounted(() => {
    timer.stop()
    wheel.resetTimers()
  })

  const segments = computed(() =>
    engine.getWheelSegments(session.value?.config.enableSurprises ?? true),
  )

  const remainingQuestions = computed(() =>
    session.value
      ? Math.max(
          0,
          session.value.questions.length - session.value.nextQuestionIndex,
        )
      : 0,
  )

  const activeTeam = computed(
    () => session.value?.teams[session.value.activeTeamIndex] ?? null,
  )

  const activeQuestion = computed<QuestionItem | null>(() => {
    const s = session.value
    if (s?.activeModal?.kind !== 'QUESTION') return null
    return s.questions[s.activeModal.questionIndex] ?? null
  })

  const activePoints = computed(() => {
    const s = session.value
    const q = activeQuestion.value
    if (!s || !q || s.activeModal?.kind !== 'QUESTION') return 0
    return (q.points ?? s.config.basePoints) * s.activeModal.multiplier
  })

  const rankings = computed(() =>
    session.value ? engine.getSpinRankings(session.value) : [],
  )

  function commit(next: SpinWheelSession): void {
    session.value = next
    saveSpinWheelSession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    }
  }

  function onSpin(forcedIndex?: number): void {
    if (!session.value || session.value.activeModal || wheel.spinning.value)
      return
    wheel.spin(
      segments.value,
      (segment) => {
        if (!session.value) return
        const next = engine.landOnSegment(session.value, segment.kind)
        commit(next)
        sound.play('open')
        if (
          next.activeModal?.kind === 'QUESTION' &&
          next.config.timerSeconds > 0
        ) {
          timer.start(next.config.timerSeconds)
        }
      },
      forcedIndex,
    )
  }

  function onRevealAnswer(): void {
    if (session.value) commit(engine.revealSpinAnswer(session.value))
  }

  function onJudgeShort(isCorrect: boolean, winnerTeamId?: string): void {
    if (!session.value) return
    timer.stop()
    sound.play(isCorrect ? 'correct' : 'wrong')
    commit(engine.judgeSpinShort(session.value, isCorrect, winnerTeamId))
  }

  function onSelectChoice(key: ChoiceKey): void {
    if (!session.value || activeQuestion.value?.type !== 'MULTIPLE_CHOICE')
      return
    timer.pause()
    sound.play(key === activeQuestion.value.correctKey ? 'correct' : 'wrong')
    commit(engine.selectSpinChoice(session.value, key))
  }

  function onAwardRebutan(teamId: string | null): void {
    if (!session.value) return
    timer.stop()
    if (teamId) sound.play('bonus')
    commit(engine.awardRebutanWinner(session.value, teamId))
  }

  function onCloseResolved(): void {
    if (!session.value) return
    timer.stop()
    commit(engine.closeResolvedSpinQuestion(session.value))
  }

  function onApplySurprise(targetTeamId?: string): void {
    if (session.value?.activeModal?.kind !== 'SURPRISE') return
    const kind = session.value.activeModal.surpriseKind
    sound.play(kind === 'BONUS' ? 'bonus' : kind === 'BOMB' ? 'bomb' : 'swap')
    commit(engine.applySpinSurprise(session.value, targetTeamId))
  }

  function onCancelModal(): void {
    if (!session.value) return
    timer.stop()
    commit(engine.cancelSpinModal(session.value))
  }

  function onSelectTeam(teamId: string): void {
    if (session.value) commit(engine.selectSpinTeam(session.value, teamId))
  }

  function onAdjustScore(payload: { teamId: string; delta: number }): void {
    if (session.value)
      commit(
        engine.adjustSpinScore(session.value, payload.teamId, payload.delta),
      )
  }

  function onUndo(): void {
    if (!session.value) return
    timer.stop()
    wheel.resetTimers()
    commit(engine.undoSpinAction(session.value))
  }

  function onFinishGame(): void {
    if (!session.value) return
    wheel.resetTimers()
    commit(engine.finishSpinGame(session.value))
  }

  function onToggleMute(): void {
    muted.value = sound.toggleMute()
  }

  async function onReplay(): Promise<void> {
    if (!session.value) return
    try {
      const pack = await bank.getPack(session.value.config.packId)
      if (!pack || pack.questions.length === 0) {
        toast.error('Paket soal tidak ditemukan. Silakan pilih paket lagi.')
        clearSpinWheelSession()
        await router.push('/main/roda-putar')
        return
      }
      commit(engine.createSpinWheelSession(pack, session.value.config))
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    clearSpinWheelSession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    wheel,
    segments,
    remainingQuestions,
    activeTeam,
    activeQuestion,
    activePoints,
    rankings,
    onSpin,
    onRevealAnswer,
    onJudgeShort,
    onSelectChoice,
    onAwardRebutan,
    onCloseResolved,
    onApplySurprise,
    onCancelModal,
    onSelectTeam,
    onAdjustScore,
    onUndo,
    onFinishGame,
    onToggleMute,
    onReplay,
    onExitHub,
  }
}
