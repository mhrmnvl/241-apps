import { computed, ref, watch } from 'vue'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { examGradingService } from '../services/examGradingService'
import type { GradingItem } from '../types'
import {
  answerText,
  booleanAnswer,
  booleanLabel,
  chosenKeys,
  isAnswered,
  isCorrectable,
} from '../types'
import type { GradeOptionView } from '../components/GradeItemOptionsList.vue'

export function useGradeItemForm(
  props: {
    open: boolean
    sessionId: string
    item: GradingItem | null
    canGrade: boolean
  },
  callbacks: {
    onGraded: (item: GradingItem) => void
    onClose: () => void
  },
) {
  const points = computed(() => props.item?.points ?? 0)
  const correcting = computed(
    () => props.item !== null && isCorrectable(props.item),
  )

  const formSchema = toTypedSchema(
    z
      .object({
        score: z
          .number({ error: 'Poin wajib diisi' })
          .int('Poin harus bilangan bulat')
          .min(0, 'Poin minimal 0'),
        note: z.string().max(500, 'Catatan maksimal 500 karakter'),
      })
      .superRefine((value, ctx) => {
        if (value.score > points.value) {
          ctx.addIssue({
            code: 'custom',
            path: ['score'],
            message: `Poin maksimal ${points.value}`,
          })
        }
        if (correcting.value && value.note.trim() === '') {
          ctx.addIssue({
            code: 'custom',
            path: ['note'],
            message: 'Alasan koreksi wajib diisi',
          })
        }
      }),
  )

  const { handleSubmit, isSubmitting, resetForm } = useForm({
    validationSchema: formSchema,
    initialValues: {
      score: props.item?.score ?? undefined,
      note: props.item?.note ?? '',
    },
  })

  const saveError = ref<string | null>(null)

  watch(
    () => [props.item?.questionId, props.open] as const,
    () => {
      saveError.value = null
      resetForm({
        values: {
          score: props.item?.score ?? undefined,
          note: props.item?.note ?? '',
        },
      })
    },
  )

  const answer = computed(() => answerText(props.item?.answer ?? null))
  const chosen = computed(() => new Set(chosenKeys(props.item?.answer ?? null)))
  const correct = computed(() => new Set(props.item?.correctKeys ?? []))
  const hasAnswer = computed(() => isAnswered(props.item?.answer ?? null))

  const options = computed<GradeOptionView[]>(() => {
    const item = props.item
    if (item === null) return []
    if (item.choices) {
      return item.choices.map((choice) => ({
        key: choice.key,
        label: `${choice.key}.`,
        html: choice.html,
        text: '',
        correct: correct.value.has(choice.key),
        chosen: chosen.value.has(choice.key),
      }))
    }
    if (item.type === 'TRUE_FALSE') {
      const selected = booleanAnswer(item.answer)
      return [true, false].map((value) => ({
        key: String(value),
        label: '',
        html: null,
        text: booleanLabel(value),
        correct: item.correctValue === value,
        chosen: selected === value,
      }))
    }
    return []
  })

  const gradable = computed(
    () => props.canGrade && (props.item?.manual === true || correcting.value),
  )

  const onSubmit = handleSubmit(async (form) => {
    const item = props.item
    if (item === null) return
    saveError.value = null
    const graded = await examGradingService.grade(
      props.sessionId,
      item.questionId,
      {
        score: form.score,
        note: form.note.trim() || undefined,
      },
    )
    if (!graded) {
      saveError.value = 'Nilai gagal disimpan.'
      return
    }
    callbacks.onGraded(graded)
    callbacks.onClose()
  })

  return {
    correcting,
    isSubmitting,
    saveError,
    answer,
    hasAnswer,
    options,
    gradable,
    onSubmit,
  }
}
