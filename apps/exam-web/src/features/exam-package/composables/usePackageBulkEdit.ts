import { computed, ref, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import type { QuestionContent, QuestionDraft } from '@/features/exam-bank/types'
import { plainExcerpt } from '@/features/exam-bank/utils/plainText'
import {
  cleanContent,
  validateDraft,
} from '@/features/exam-bank/utils/questionDraft'
import { examPackageService } from '../services/examPackageService'
import type { EditCard, EditChange, ExamPackageView } from '../types'

export function isEditCardChanged(card: EditCard): boolean {
  return (
    card.bodyHtml !== card.original.bodyHtml ||
    card.points !== card.original.points ||
    JSON.stringify(card.content) !== JSON.stringify(card.original.content)
  )
}

export function usePackageBulkEdit(
  packageId: Ref<string>,
  pkg: Ref<ExamPackageView | null>,
) {
  const router = useRouter()
  const cards = ref<EditCard[]>([])
  const activeIndex = ref(0)
  const saving = ref(false)
  const formError = ref<string | null>(null)
  let cardSeq = 0

  const activeCard = computed<EditCard | null>(
    () => cards.value[activeIndex.value] ?? null,
  )
  const changedCards = computed(() => cards.value.filter(isEditCardChanged))
  const dirtyCount = computed(() => changedCards.value.length)

  function toCard(
    questionId: string,
    type: EditCard['type'],
    bodyHtml: string,
    content: QuestionContent,
    points: number,
  ): EditCard {
    cardSeq += 1
    return {
      key: `ubah-${cardSeq}`,
      questionId,
      type,
      bodyHtml,
      content,
      points,
      original: { bodyHtml, content, points },
      error: null,
    }
  }

  async function loadCards() {
    const items = pkg.value?.items ?? []
    const loaded: EditCard[] = []
    for (const item of items) {
      const detail = await examPackageService.loadQuestion(
        packageId.value,
        item.questionId,
      )
      if (detail === null) continue
      loaded.push(
        toCard(
          item.questionId,
          detail.type,
          detail.current.bodyHtml,
          detail.current.content,
          detail.current.points,
        ),
      )
    }
    cards.value = loaded
    activeIndex.value = 0
  }

  function snippetOf(card: EditCard): string {
    const text = plainExcerpt(card.bodyHtml, 60)
    return text === '' ? 'Soal kosong' : text
  }

  function selectCard(index: number) {
    activeIndex.value = index
  }

  function addPoints(value: string | number) {
    if (!activeCard.value) return
    const text = String(value).replace(',', '.')
    activeCard.value.points = text === '' ? Number.NaN : Number(text)
    activeCard.value.error = null
  }

  function setDraft(next: QuestionDraft) {
    const card = activeCard.value
    if (!card) return
    card.bodyHtml = next.bodyHtml
    card.content = next.content
    card.error = null
  }

  function resetAll() {
    for (const card of cards.value) {
      card.bodyHtml = card.original.bodyHtml
      card.content = card.original.content
      card.points = card.original.points
      card.error = null
    }
    formError.value = null
  }

  async function save() {
    if (saving.value) return
    formError.value = null

    for (const card of cards.value) {
      card.error = isEditCardChanged(card)
        ? validateDraft(card.type, card.bodyHtml, card.content, card.points)
        : null
    }

    const targets = changedCards.value.filter((card) => card.error === null)
    if (targets.length === 0) {
      formError.value = 'Belum ada soal yang diubah.'
      return
    }

    saving.value = true
    const failed: EditCard[] = []
    for (const card of targets) {
      const change: EditChange = { questionId: card.questionId }
      if (card.bodyHtml !== card.original.bodyHtml)
        change.bodyHtml = card.bodyHtml
      if (card.points !== card.original.points) change.points = card.points
      if (
        JSON.stringify(card.content) !== JSON.stringify(card.original.content)
      ) {
        change.content = cleanContent(card.type, card.content)
      }
      const result = await examPackageService.updateQuestion(
        packageId.value,
        card.questionId,
        {
          ...(change.bodyHtml !== undefined
            ? { bodyHtml: change.bodyHtml }
            : {}),
          ...(change.content !== undefined ? { content: change.content } : {}),
          ...(change.points !== undefined ? { points: change.points } : {}),
        },
      )
      if (!result.success) {
        card.error = result.error
        failed.push(card)
        continue
      }
      card.original = {
        bodyHtml: card.bodyHtml,
        content: card.content,
        points: card.points,
      }
    }
    saving.value = false

    if (failed.length === 0) {
      await router.push(`/exam/packages/${packageId.value}`)
      return
    }
    formError.value = `${failed.length} soal gagal disimpan. Perbaiki lalu simpan lagi.`
    activeIndex.value = cards.value.findIndex((card) => card.error !== null)
  }

  return {
    cards,
    activeIndex,
    activeCard,
    dirtyCount,
    saving,
    formError,
    isChanged: isEditCardChanged,
    loadCards,
    snippetOf,
    selectCard,
    addPoints,
    setDraft,
    resetAll,
    save,
  }
}
