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
  clearTimeBombSession,
  loadTimeBombSession,
  saveTimeBombSession,
} from '../domain/session-storage'
import type { TimeBombSession } from '../domain/types'

export function useTimeBombBoard() {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<TimeBombSession | null>(loadTimeBombSession())
  const roundFuseTotal = ref<number>(session.value?.config.fuseSeconds ?? 60)
  const feedback = ref<{ tone: 'good' | 'bad'; text: string } | null>(null)
  let feedbackTimer: number | null = null

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => {
      const s = session.value
      if (s?.phase !== 'TICKING') return
      sound.play('bomb')
      commit(engine.triggerBombExplosion(s))
    },
  })

  function showFeedback(tone: 'good' | 'bad', text: string): void {
    feedback.value = { tone, text }
    if (feedbackTimer !== null) window.clearTimeout(feedbackTimer)
    feedbackTimer = window.setTimeout(() => {
      feedback.value = null
      feedbackTimer = null
    }, 1800)
  }

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/bom-waktu')
      return
    }
    if (s.phase === 'TICKING') {
      roundFuseTotal.value = s.config.fuseSeconds
      timer.start(s.config.fuseSeconds)
    }
  })

  onUnmounted(() => {
    timer.stop()
    if (feedbackTimer !== null) window.clearTimeout(feedbackTimer)
  })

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
  const explodedTeam = computed(() => {
    const s = session.value
    const idx = s?.explodedTeamIndex
    return s && idx !== null && idx !== undefined
      ? (s.teams[idx] ?? null)
      : null
  })
  const activeQuestion = computed<QuestionItem | null>(() => {
    const s = session.value
    return s?.phase === 'TICKING'
      ? (s.questions[s.currentQuestionIndex] ?? null)
      : null
  })
  const activePoints = computed(
    () => activeQuestion.value?.points ?? session.value?.config.basePoints ?? 0,
  )
  const rankings = computed(() =>
    session.value ? engine.getTimeBombRankings(session.value) : [],
  )

  function commit(next: TimeBombSession): void {
    session.value = next
    saveTimeBombSession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    }
  }

  function onStartRound(): void {
    const s = session.value
    if (s?.phase !== 'READY') return
    const cfg = s.config
    const minFuse = Math.max(20, Math.round(cfg.fuseSeconds * 0.55))
    const chosenFuse = cfg.secretFuse
      ? minFuse + Math.floor(Math.random() * (cfg.fuseSeconds - minFuse + 1))
      : cfg.fuseSeconds
    roundFuseTotal.value = chosenFuse
    const next = engine.startBombRound(s)
    commit(next)
    sound.play('open')
    if (next.phase === 'TICKING') {
      timer.start(chosenFuse)
    }
  }

  const onRevealAnswer = () =>
    session.value && commit(engine.revealTimeBombAnswer(session.value))
  const onSelectTeam = (teamId: string) =>
    session.value && commit(engine.selectTimeBombTeam(session.value, teamId))
  const onAdjustScore = (p: { teamId: string; delta: number }) =>
    session.value &&
    commit(engine.adjustTimeBombScore(session.value, p.teamId, p.delta))
  const onToggleMute = () => {
    muted.value = sound.toggleMute()
  }

  function applyAnswerOutcome(next: TimeBombSession, isCorrect: boolean): void {
    const nextHolder = next.teams[next.activeTeamIndex]?.name ?? ''
    sound.play(isCorrect ? 'correct' : 'wrong')
    showFeedback(
      isCorrect ? 'good' : 'bad',
      isCorrect
        ? `Benar! Bom dioper ke ${nextHolder}`
        : `Belum tepat! Bom tetap di ${nextHolder}`,
    )
    commit(next)
  }

  function onJudgeShort(isCorrect: boolean): void {
    if (!session.value) return
    applyAnswerOutcome(
      engine.judgeTimeBombShort(session.value, isCorrect),
      isCorrect,
    )
  }

  function onSelectChoice(key: ChoiceKey): void {
    if (!session.value || activeQuestion.value?.type !== 'MULTIPLE_CHOICE')
      return
    applyAnswerOutcome(
      engine.answerTimeBombChoice(session.value, key),
      activeQuestion.value.correctKey === key,
    )
  }

  function onProceedExplosion(): void {
    if (!session.value) return
    timer.stop()
    commit(engine.proceedAfterExplosion(session.value))
  }

  function onUndo(): void {
    if (!session.value) return
    const prev = engine.undoTimeBombAction(session.value)
    commit(prev)
    if (prev.phase !== 'TICKING') timer.stop()
  }

  function onFinishGame(): void {
    if (!session.value) return
    timer.stop()
    commit(engine.finishTimeBombGame(session.value))
  }

  async function onReplay(): Promise<void> {
    if (!session.value) return
    try {
      const pack = await bank.getPack(session.value.config.packId)
      if (!pack || pack.questions.length === 0) {
        toast.error('Paket soal tidak ditemukan. Silakan pilih paket lagi.')
        clearTimeBombSession()
        await router.push('/main/bom-waktu')
        return
      }
      timer.stop()
      commit(engine.createTimeBombSession(pack, session.value.config))
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    timer.stop()
    clearTimeBombSession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    roundFuseTotal,
    feedback,
    remainingQuestions,
    activeTeam,
    explodedTeam,
    activeQuestion,
    activePoints,
    rankings,
    onStartRound,
    onRevealAnswer,
    onJudgeShort,
    onSelectChoice,
    onProceedExplosion,
    onSelectTeam,
    onAdjustScore,
    onUndo,
    onFinishGame,
    onToggleMute,
    onReplay,
    onExitHub,
  }
}
