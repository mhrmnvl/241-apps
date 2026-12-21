import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import type { ChoiceKey } from '@/features/question-bank/domain/types'
import { createSoundEngine } from '@/shared/audio/sound-engine'
import {
  adjustTeamScore,
  answerMultipleChoice,
  applySurprise,
  cancelOpenBox,
  closeResolvedModal,
  createMysteryBoxSession,
  finishGame,
  getTeamRankings,
  judgeShortAnswer,
  openBox,
  revealShortAnswer,
  selectActiveTeam,
  undoLastAction,
} from '../domain/engine'
import {
  clearMysteryBoxSession,
  loadMysteryBoxSession,
  saveMysteryBoxSession,
} from '../domain/session-storage'
import type { BoxCell, MysteryBoxSession } from '../domain/types'
import { useQuestionTimer } from './useQuestionTimer'

export function useMysteryBoxBoard() {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<MysteryBoxSession | null>(loadMysteryBoxSession())

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => sound.play('timeout'),
  })

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/kotak-bernomor')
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
  })

  const remainingBoxes = computed(
    () => session.value?.boxes.filter((b) => b.status === 'CLOSED').length ?? 0,
  )

  const activeBox = computed<BoxCell | null>(() => {
    const s = session.value
    if (!s?.activeModal) return null
    return s.boxes.find((b) => b.number === s.activeModal?.boxNumber) ?? null
  })

  const activeTeam = computed(
    () => session.value?.teams[session.value.activeTeamIndex] ?? null,
  )

  const rankings = computed(() =>
    session.value ? getTeamRankings(session.value.teams) : [],
  )

  function commit(next: MysteryBoxSession): void {
    session.value = next
    saveMysteryBoxSession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    }
  }

  function onUndo(): void {
    if (!session.value) return
    timer.stop()
    commit(undoLastAction(session.value))
  }

  function onOpenBox(boxNumber: number): void {
    if (!session.value) return
    const next = openBox(session.value, boxNumber)
    if (next === session.value) return
    commit(next)
    sound.play('open')
    if (next.activeModal?.kind === 'QUESTION' && next.config.timerSeconds > 0) {
      timer.start(next.config.timerSeconds)
    }
  }

  function onCancelModal(): void {
    if (!session.value) return
    timer.stop()
    commit(cancelOpenBox(session.value))
  }

  function onRevealAnswer(): void {
    if (!session.value) return
    commit(revealShortAnswer(session.value))
  }

  function onJudgeShort(isCorrect: boolean): void {
    if (!session.value) return
    timer.stop()
    sound.play(isCorrect ? 'correct' : 'wrong')
    commit(judgeShortAnswer(session.value, isCorrect))
  }

  function onSelectChoice(key: ChoiceKey): void {
    if (!session.value || activeBox.value?.kind !== 'QUESTION') return
    if (activeBox.value.question.type !== 'MULTIPLE_CHOICE') return
    timer.pause()
    sound.play(
      key === activeBox.value.question.correctKey ? 'correct' : 'wrong',
    )
    commit(answerMultipleChoice(session.value, key))
  }

  function onCloseResolved(): void {
    if (!session.value) return
    timer.stop()
    commit(closeResolvedModal(session.value))
  }

  function onApplySurprise(targetTeamId?: string): void {
    if (!session.value || activeBox.value?.kind !== 'SURPRISE') return
    const kind = activeBox.value.surpriseKind
    sound.play(kind === 'BONUS' ? 'bonus' : kind === 'BOMB' ? 'bomb' : 'swap')
    commit(applySurprise(session.value, targetTeamId))
  }

  function onSelectTeam(teamId: string): void {
    if (!session.value) return
    commit(selectActiveTeam(session.value, teamId))
  }

  function onAdjustScore(payload: { teamId: string; delta: number }): void {
    if (!session.value) return
    commit(adjustTeamScore(session.value, payload.teamId, payload.delta))
  }

  function onFinishGame(): void {
    if (!session.value) return
    commit(finishGame(session.value))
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
        clearMysteryBoxSession()
        await router.push('/main/kotak-bernomor')
        return
      }
      commit(createMysteryBoxSession(pack, session.value.config))
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    clearMysteryBoxSession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    remainingBoxes,
    activeBox,
    activeTeam,
    rankings,
    onUndo,
    onOpenBox,
    onCancelModal,
    onRevealAnswer,
    onJudgeShort,
    onSelectChoice,
    onCloseResolved,
    onApplySurprise,
    onSelectTeam,
    onAdjustScore,
    onFinishGame,
    onToggleMute,
    onReplay,
    onExitHub,
  }
}
