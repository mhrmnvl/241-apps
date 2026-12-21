import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useQuestionTimer } from '@/features/mystery-box/composables/useQuestionTimer'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import type { ChoiceKey } from '@/features/question-bank/domain/types'
import { createSoundEngine } from '@/shared/audio/sound-engine'
import * as engine from '../domain/engine'
import {
  clearJeopardySession,
  loadJeopardySession,
  saveJeopardySession,
} from '../domain/session-storage'
import type { JeopardyCell, JeopardySession } from '../domain/types'

export function useJeopardyBoard() {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<JeopardySession | null>(loadJeopardySession())

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => sound.play('timeout'),
  })

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/papan-poin')
      return
    }
    if (s.activeModal && !s.activeModal.resolved && s.config.timerSeconds > 0) {
      timer.start(s.config.timerSeconds)
    }
  })

  onUnmounted(() => timer.stop())

  const totalCells = computed(
    () =>
      session.value?.columns.reduce((sum, c) => sum + c.cells.length, 0) ?? 0,
  )
  const remainingCells = computed(
    () =>
      session.value?.columns.reduce(
        (sum, c) => sum + c.cells.filter((x) => x.status === 'CLOSED').length,
        0,
      ) ?? 0,
  )
  const activeTeam = computed(
    () => session.value?.teams[session.value.activeTeamIndex] ?? null,
  )
  const activeCell = computed<JeopardyCell | null>(() => {
    const s = session.value
    if (!s?.activeModal) return null
    return (
      engine.findJeopardyCell(s.columns, s.activeModal.cellId)?.cell ?? null
    )
  })
  const activePoints = computed(() => {
    const cell = activeCell.value
    return cell ? cell.points * (cell.isDailyDouble ? 2 : 1) : 0
  })
  const rankings = computed(() =>
    session.value ? engine.getJeopardyRankings(session.value) : [],
  )

  function commit(next: JeopardySession): void {
    session.value = next
    saveJeopardySession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    }
  }

  function onOpenCell(cellId: string): void {
    const s = session.value
    if (!s) return
    const next = engine.openJeopardyCell(s, cellId)
    if (next === s) return
    commit(next)
    const opened = engine.findJeopardyCell(next.columns, cellId)?.cell
    sound.play(opened?.isDailyDouble ? 'bonus' : 'open')
    if (next.config.timerSeconds > 0) timer.start(next.config.timerSeconds)
  }

  function onJudgeShort(isCorrect: boolean): void {
    const s = session.value
    if (!s) return
    timer.stop()
    sound.play(isCorrect ? 'correct' : 'wrong')
    commit(engine.judgeJeopardyShort(s, isCorrect))
  }

  function onSelectChoice(key: ChoiceKey): void {
    const s = session.value
    if (!s || activeCell.value?.question.type !== 'MULTIPLE_CHOICE') return
    timer.pause()
    sound.play(
      key === activeCell.value.question.correctKey ? 'correct' : 'wrong',
    )
    commit(engine.answerJeopardyChoice(s, key))
  }

  function onCloseResolved(): void {
    const s = session.value
    if (!s) return
    timer.stop()
    commit(engine.closeJeopardyResolved(s))
  }

  function onCancelModal(): void {
    const s = session.value
    if (!s) return
    timer.stop()
    commit(engine.cancelJeopardyModal(s))
  }

  const onRevealAnswer = () =>
    session.value && commit(engine.revealJeopardyAnswer(session.value))
  const onSelectTeam = (teamId: string) =>
    session.value && commit(engine.selectJeopardyTeam(session.value, teamId))
  const onAdjustScore = (p: { teamId: string; delta: number }) =>
    session.value &&
    commit(engine.adjustJeopardyScore(session.value, p.teamId, p.delta))
  const onUndo = () => {
    if (!session.value) return
    timer.stop()
    commit(engine.undoJeopardyAction(session.value))
  }
  const onFinishGame = () =>
    session.value && commit(engine.finishJeopardyGame(session.value))
  const onToggleMute = () => {
    muted.value = sound.toggleMute()
  }

  async function onReplay(): Promise<void> {
    const s = session.value
    if (!s) return
    try {
      await bank.loadPacks()
      const packs = s.config.packIds
        .map((id) => bank.packs.value.find((p) => p.id === id))
        .filter((p): p is NonNullable<typeof p> => Boolean(p))
      if (packs.length === 0) {
        toast.error('Paket soal tidak ditemukan. Silakan pilih paket lagi.')
        clearJeopardySession()
        await router.push('/main/papan-poin')
        return
      }
      commit(engine.createJeopardySession(packs, s.config))
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    timer.stop()
    clearJeopardySession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    totalCells,
    remainingCells,
    activeTeam,
    activeCell,
    activePoints,
    rankings,
    onOpenCell,
    onRevealAnswer,
    onJudgeShort,
    onSelectChoice,
    onCloseResolved,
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
