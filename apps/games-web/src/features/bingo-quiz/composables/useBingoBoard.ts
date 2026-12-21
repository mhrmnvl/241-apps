import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useQuestionTimer } from '@/features/mystery-box/composables/useQuestionTimer'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import type { ChoiceKey } from '@/features/question-bank/domain/types'
import { createSoundEngine } from '@/shared/audio/sound-engine'
import * as engine from '../domain/engine'
import {
  clearBingoSession,
  loadBingoSession,
  saveBingoSession,
} from '../domain/session-storage'
import type { BingoCell, BingoSession } from '../domain/types'

export function useBingoBoard() {
  const router = useRouter()
  const bank = useQuestionBank()
  const sound = createSoundEngine()
  const muted = ref(sound.isMuted())
  const session = ref<BingoSession | null>(loadBingoSession())

  const timer = useQuestionTimer({
    onTick: () => sound.play('tick'),
    onTimeout: () => sound.play('timeout'),
  })

  onMounted(() => {
    const s = session.value
    if (!s) {
      void router.replace('/main/bingo-strategi')
      return
    }
    if (s.activeModal && !s.activeModal.resolved && s.config.timerSeconds > 0) {
      timer.start(s.config.timerSeconds)
    }
  })

  onUnmounted(() => timer.stop())

  const remainingCells = computed(
    () =>
      session.value?.cells.filter((c) => c.ownerTeamId === null && !c.blocked)
        .length ?? 0,
  )
  const activeTeam = computed(
    () => session.value?.teams[session.value.activeTeamIndex] ?? null,
  )
  const activeCell = computed<BingoCell | null>(() => {
    const s = session.value
    if (!s?.activeModal) return null
    return s.cells[s.activeModal.cellIndex] ?? null
  })
  const winningIndices = computed(() =>
    session.value
      ? engine.getWinningCellIndices(session.value)
      : new Set<number>(),
  )
  const rankings = computed(() =>
    session.value ? engine.getBingoRankings(session.value) : [],
  )

  function commit(next: BingoSession): void {
    const prevLines = session.value?.completedLines.length ?? 0
    session.value = next
    saveBingoSession(next)
    if (next.phase === 'FINISHED') {
      timer.stop()
      sound.play('finish')
    } else if (next.completedLines.length > prevLines) {
      sound.play('bonus')
    }
  }

  function onOpenCell(index: number): void {
    const s = session.value
    if (!s) return
    const next = engine.openBingoCell(s, index)
    if (next === s) return
    commit(next)
    sound.play('open')
    if (next.config.timerSeconds > 0) timer.start(next.config.timerSeconds)
  }

  function onJudgeShort(isCorrect: boolean): void {
    const s = session.value
    if (!s) return
    timer.stop()
    sound.play(isCorrect ? 'correct' : 'wrong')
    commit(engine.judgeBingoShort(s, isCorrect))
  }

  function onSelectChoice(key: ChoiceKey): void {
    const s = session.value
    if (!s || activeCell.value?.question.type !== 'MULTIPLE_CHOICE') return
    timer.pause()
    sound.play(
      key === activeCell.value.question.correctKey ? 'correct' : 'wrong',
    )
    commit(engine.answerBingoChoice(s, key))
  }

  function onCloseResolved(): void {
    const s = session.value
    if (!s) return
    timer.stop()
    commit(engine.closeBingoResolved(s))
  }

  function onCancelModal(): void {
    const s = session.value
    if (!s) return
    timer.stop()
    commit(engine.cancelBingoModal(s))
  }

  const onRevealAnswer = () =>
    session.value && commit(engine.revealBingoAnswer(session.value))
  const onSelectTeam = (teamId: string) =>
    session.value && commit(engine.selectBingoTeam(session.value, teamId))
  const onAdjustScore = (p: { teamId: string; delta: number }) =>
    session.value &&
    commit(engine.adjustBingoScore(session.value, p.teamId, p.delta))
  const onUndo = () => {
    if (!session.value) return
    timer.stop()
    commit(engine.undoBingoAction(session.value))
  }
  const onFinishGame = () =>
    session.value && commit(engine.finishBingoGame(session.value))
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
        clearBingoSession()
        await router.push('/main/bingo-strategi')
        return
      }
      commit(engine.createBingoSession(pack, s.config))
    } catch {
      toast.error('Gagal memuat paket soal dari penyimpanan browser.')
    }
  }

  async function onExitHub(): Promise<void> {
    timer.stop()
    clearBingoSession()
    await router.push('/')
  }

  return {
    session,
    muted,
    timer,
    remainingCells,
    activeTeam,
    activeCell,
    winningIndices,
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
