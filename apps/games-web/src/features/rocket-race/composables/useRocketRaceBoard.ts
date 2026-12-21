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
  clearRocketRaceSession,
  loadRocketRaceSession,
  saveRocketRaceSession,
} from '../domain/session-storage'
import type { RocketRaceSession } from '../domain/types'

export function useRocketRaceBoard() {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<RocketRaceSession | null>(loadRocketRaceSession())

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => sound.play('timeout'),
  })

  function restartQuestionTimer(s: RocketRaceSession): void {
    if (s.phase === 'PLAYING' && !s.resolved && s.config.timerSeconds > 0) {
      timer.start(s.config.timerSeconds)
    } else {
      timer.stop()
    }
  }

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/balap-roket')
      return
    }
    restartQuestionTimer(s)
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
  const activeTeam = computed(
    () => session.value?.teams[session.value.activeTeamIndex] ?? null,
  )
  const activeQuestion = computed<QuestionItem | null>(() => {
    const s = session.value
    return s?.phase === 'PLAYING'
      ? (s.questions[s.currentQuestionIndex] ?? null)
      : null
  })
  const rankings = computed(() =>
    session.value ? engine.getRocketRankings(session.value) : [],
  )

  function commit(next: RocketRaceSession, restartTimer = false): void {
    session.value = next
    saveRocketRaceSession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    } else if (restartTimer) {
      restartQuestionTimer(next)
    }
  }

  function onJudgeShort(isCorrect: boolean, winnerTeamId?: string): void {
    const s = session.value
    if (!s) return
    sound.play(isCorrect ? 'correct' : 'wrong')
    commit(engine.judgeRocketShort(s, isCorrect, winnerTeamId), true)
  }

  function onSelectChoice(key: ChoiceKey): void {
    const s = session.value
    if (!s || activeQuestion.value?.type !== 'MULTIPLE_CHOICE') return
    timer.pause()
    sound.play(key === activeQuestion.value.correctKey ? 'correct' : 'wrong')
    commit(engine.selectRocketChoice(s, key), false)
  }

  function onAwardRebutan(teamId: string | null): void {
    const s = session.value
    if (!s) return
    if (teamId) sound.play('bonus')
    commit(engine.awardRocketRebutan(s, teamId), true)
  }

  function onCloseResolved(): void {
    const s = session.value
    if (!s) return
    commit(engine.closeRocketResolved(s), true)
  }

  const onRevealAnswer = () =>
    session.value && commit(engine.revealRocketAnswer(session.value))
  const onSelectTeam = (teamId: string) =>
    session.value && commit(engine.selectRocketTeam(session.value, teamId))
  const onNudgeStep = (payload: { teamId: string; delta: number }) =>
    session.value &&
    commit(engine.nudgeRocketStep(session.value, payload.teamId, payload.delta))
  const onUndo = () =>
    session.value && commit(engine.undoRocketAction(session.value), true)
  const onFinishGame = () =>
    session.value && commit(engine.finishRocketGame(session.value))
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
        clearRocketRaceSession()
        await router.push('/main/balap-roket')
        return
      }
      commit(engine.createRocketRaceSession(pack, s.config), true)
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    timer.stop()
    clearRocketRaceSession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    remainingQuestions,
    activeTeam,
    activeQuestion,
    rankings,
    onRevealAnswer,
    onJudgeShort,
    onSelectChoice,
    onAwardRebutan,
    onCloseResolved,
    onSelectTeam,
    onNudgeStep,
    onUndo,
    onFinishGame,
    onToggleMute,
    onReplay,
    onExitHub,
  }
}
