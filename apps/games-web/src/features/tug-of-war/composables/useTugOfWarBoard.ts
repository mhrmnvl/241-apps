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
  clearTugOfWarSession,
  loadTugOfWarSession,
  saveTugOfWarSession,
} from '../domain/session-storage'
import type { TugOfWarSession, TugSide } from '../domain/types'

export function useTugOfWarBoard() {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<TugOfWarSession | null>(loadTugOfWarSession())

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => sound.play('timeout'),
  })

  function restartTimer(s: TugOfWarSession): void {
    if (s.phase === 'PLAYING' && !s.resolved && s.config.timerSeconds > 0) {
      timer.start(s.config.timerSeconds)
    } else {
      timer.stop()
    }
  }

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/tarik-tambang')
      return
    }
    restartTimer(s)
  })

  onUnmounted(() => timer.stop())

  const remainingQuestions = computed(() =>
    session.value
      ? Math.max(
          0,
          session.value.questions.length - session.value.currentQuestionIndex,
        )
      : 0,
  )
  const activeQuestion = computed<QuestionItem | null>(() => {
    const s = session.value
    return s?.phase === 'PLAYING'
      ? (s.questions[s.currentQuestionIndex] ?? null)
      : null
  })
  const rankings = computed(() =>
    session.value ? engine.getTugRankings(session.value) : [],
  )

  function commit(next: TugOfWarSession, resetTimer = false): void {
    session.value = next
    saveTugOfWarSession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    } else if (resetTimer) {
      restartTimer(next)
    }
  }

  function onAwardPull(side: TugSide | null): void {
    const s = session.value
    if (!s) return
    sound.play(side ? 'bonus' : 'wrong')
    commit(engine.awardTugPull(s, side), true)
  }

  function onJudgeTurn(isCorrect: boolean): void {
    const s = session.value
    if (!s) return
    sound.play(isCorrect ? 'correct' : 'wrong')
    commit(engine.judgeTugTurnShort(s, isCorrect), true)
  }

  function onSelectChoice(key: ChoiceKey): void {
    const s = session.value
    if (!s || activeQuestion.value?.type !== 'MULTIPLE_CHOICE') return
    timer.pause()
    sound.play(key === activeQuestion.value.correctKey ? 'correct' : 'wrong')
    commit(engine.selectTugChoice(s, key), false)
  }

  function onCloseResolved(): void {
    const s = session.value
    if (s) commit(engine.closeTugResolved(s), true)
  }

  const onRevealAnswer = () =>
    session.value && commit(engine.revealTugAnswer(session.value))
  const onNudgeRope = (delta: number) =>
    session.value && commit(engine.nudgeTugRope(session.value, delta))
  const onUndo = () =>
    session.value && commit(engine.undoTugAction(session.value), true)
  const onFinishGame = () =>
    session.value && commit(engine.finishTugGame(session.value))
  const onToggleMute = () => {
    muted.value = sound.toggleMute()
  }

  async function onReplay(): Promise<void> {
    const s = session.value
    if (!s) return
    try {
      const pack = await bank.getPack(s.config.packId)
      if (!pack || pack.questions.length === 0) {
        toast.error('Paket soal tidak ditemukan. Silakan pilih paket lagi.')
        clearTugOfWarSession()
        await router.push('/main/tarik-tambang')
        return
      }
      commit(engine.createTugOfWarSession(pack, s.config), true)
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    timer.stop()
    clearTugOfWarSession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    remainingQuestions,
    activeQuestion,
    rankings,
    onAwardPull,
    onJudgeTurn,
    onSelectChoice,
    onCloseResolved,
    onRevealAnswer,
    onNudgeRope,
    onUndo,
    onFinishGame,
    onToggleMute,
    onReplay,
    onExitHub,
  }
}
