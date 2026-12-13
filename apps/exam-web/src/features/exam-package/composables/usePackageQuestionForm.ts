import { computed, ref, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { examBankService } from '@/features/exam-bank/services/examBankService'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import {
  QUESTION_TYPES,
  type NamedOption,
  type QuestionDetail,
  type QuestionDraft,
  type QuestionType,
} from '@/features/exam-bank/types'
import {
  cleanContent,
  emptyContent,
  validateDraft,
} from '@/features/exam-bank/utils/questionDraft'
import { examPackageService } from '../services/examPackageService'
import type { DraftCard, ExamPackageView } from '../types'
import {
  createDraftCard,
  parseQuestionPoints,
  saveDraftCards,
  snippetOfDraft,
  validateDraftCard,
} from '../utils/questionCardHelpers'

interface BuilderHandle {
  pkg: Ref<ExamPackageView | null>
  notFound: Ref<boolean>
  load: () => Promise<void>
}

export function usePackageQuestionForm(
  packageId: Ref<string>,
  questionId: Ref<string | null>,
  builder: BuilderHandle,
) {
  const router = useRouter()
  const store = useExamBankStore()
  const isEdit = computed(() => questionId.value !== null)
  const type = ref<QuestionType>('MULTIPLE_CHOICE')
  const draft = ref<QuestionDraft>({
    bodyHtml: '',
    content: emptyContent('MULTIPLE_CHOICE'),
    points: 1,
  })
  const detail = ref<QuestionDetail | null>(null)
  const teachers = ref<NamedOption[]>([])
  const saving = ref(false)
  const loading = ref(true)
  const formError = ref<string | null>(null)
  const cards = ref<DraftCard[]>([createDraftCard()])
  const activeIndex = ref(0)
  const sheetOpen = ref(false)
  const confirmOpen = ref(false)

  const validCards = computed(() =>
    cards.value.filter((card) => validateDraftCard(card) === null),
  )
  const batchAuthorId = computed({
    get: () => cards.value[0]?.authorId ?? '',
    set: (value: string) => {
      for (const card of cards.value) card.authorId = value
    },
  })
  const activeCard = computed(() => cards.value[activeIndex.value] ?? null)
  const validTotalPoints = computed(() =>
    validCards.value.reduce((sum, card) => sum + card.draft.points, 0),
  )

  async function init() {
    loading.value = true
    await builder.load()
    if (builder.notFound.value) {
      await router.replace('/exam/packages')
      return
    }
    if (questionId.value !== null) {
      const loaded = await examPackageService.loadQuestion(
        packageId.value,
        questionId.value,
      )
      if (loaded === null) {
        await router.replace(`/exam/packages/${packageId.value}`)
        return
      }
      detail.value = loaded
      type.value = loaded.type
      draft.value = {
        bodyHtml: loaded.current.bodyHtml,
        content: loaded.current.content,
        points: loaded.current.points,
      }
    } else if (builder.pkg.value) {
      await examBankService.loadReferences()
      if (store.manageAll) {
        teachers.value = await examBankService.loadTeachers(
          builder.pkg.value.subjectId,
        )
      }
    }
    loading.value = false
  }

  function selectCard(index: number) {
    activeIndex.value = index
  }

  function addCard() {
    cards.value.push(createDraftCard())
    selectCard(cards.value.length - 1)
  }

  function removeCard(index: number) {
    if (cards.value.length === 1) return
    cards.value.splice(index, 1)
    if (index < activeIndex.value) activeIndex.value -= 1
    activeIndex.value = Math.min(activeIndex.value, cards.value.length - 1)
  }

  function setDraft(card: DraftCard, next: QuestionDraft) {
    card.draft = next
    card.error = null
  }

  function setCardPoints(card: DraftCard, value: string | number) {
    card.draft = { ...card.draft, points: parseQuestionPoints(value) }
    card.error = null
  }

  function setEditPoints(value: string | number) {
    draft.value = { ...draft.value, points: parseQuestionPoints(value) }
  }

  function changeType(card: DraftCard, value: AcceptableValue) {
    const next = QUESTION_TYPES.find((option) => option === value)
    if (next === undefined) return
    card.type = next
    card.draft = { ...card.draft, content: emptyContent(next) }
    card.error = null
  }

  async function saveEdit() {
    const problem = validateDraft(
      type.value,
      draft.value.bodyHtml,
      draft.value.content,
      draft.value.points,
    )
    if (problem) {
      formError.value = problem
      return
    }
    if (questionId.value === null) return
    saving.value = true
    formError.value = null
    const result = await examPackageService.updateQuestion(
      packageId.value,
      questionId.value,
      {
        bodyHtml: draft.value.bodyHtml,
        content: cleanContent(type.value, draft.value.content),
        points: draft.value.points,
      },
    )
    saving.value = false
    if (!result.success) {
      formError.value = result.error
      return
    }
    await router.push(`/exam/packages/${packageId.value}`)
  }

  async function saveBulk() {
    if (saving.value) return
    formError.value = null
    for (const card of cards.value) card.error = validateDraftCard(card)
    if (cards.value.every((card) => card.error !== null)) {
      formError.value = 'Isi dulu minimal satu soal.'
      return
    }
    saving.value = true
    const remaining = await saveDraftCards(packageId.value, cards.value)
    saving.value = false
    if (remaining.length === 0) {
      await router.push(`/exam/packages/${packageId.value}`)
      return
    }
    cards.value = remaining
    activeIndex.value = 0
    formError.value = `${remaining.length} soal belum tersimpan. Perbaiki lalu simpan lagi.`
  }

  function save() {
    if (isEdit.value) return void saveEdit()
    confirmOpen.value = true
  }

  async function confirmSave() {
    await saveBulk()
    if (formError.value === null) confirmOpen.value = false
  }

  return {
    isEdit,
    type,
    draft,
    detail,
    teachers,
    saving,
    loading,
    formError,
    cards,
    validCards,
    activeIndex,
    sheetOpen,
    confirmOpen,
    batchAuthorId,
    activeCard,
    validTotalPoints,
    init,
    snippetOf: snippetOfDraft,
    selectCard,
    addCard,
    removeCard,
    setDraft,
    setCardPoints,
    setEditPoints,
    changeType,
    save,
    confirmSave,
  }
}
