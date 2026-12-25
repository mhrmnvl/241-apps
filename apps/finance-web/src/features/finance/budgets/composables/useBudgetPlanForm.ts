import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { toDateInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { isOperationalFund } from '../../shared/format'
import type {
  AcademicYearRefItem,
  BudgetPlanItem,
  CreateBudgetPlanPayload,
  FundItem,
  TransactionCategoryItem,
  UpdateBudgetPlanPayload,
} from '../../shared/types'
import {
  createBudgetPlanSchema,
  type BudgetLineDraft,
} from '../schemas/budgetSchema'

export interface BudgetLineRowState extends BudgetLineDraft {
  _key: string
}

interface BudgetPlanFormProps {
  open: boolean
  editing: BudgetPlanItem | null
  academicYears: AcademicYearRefItem[]
  funds: FundItem[]
  categories: TransactionCategoryItem[]
}

export function useBudgetPlanForm(
  props: BudgetPlanFormProps,
  callbacks: {
    onCreate: (payload: CreateBudgetPlanPayload) => void
    onUpdate: (id: string, payload: UpdateBudgetPlanPayload) => void
  },
) {
  let nextLineSeq = 1
  function createEmptyLine(): BudgetLineRowState {
    return {
      _key: `budget-line-${nextLineSeq++}`,
      fundId: '',
      categoryId: '',
      plannedAmount: 0,
      note: '',
    }
  }

  const academicYearId = ref('')
  const name = ref('')
  const startDate = ref(todayWib())
  const endDate = ref(todayWib())
  const lines = ref<BudgetLineRowState[]>([createEmptyLine()])
  const validationError = ref<string | null>(null)

  const operationalFunds = computed(() =>
    props.funds.filter((fund) => fund.isActive && isOperationalFund(fund)),
  )
  const savingsFundIds = computed(
    () =>
      new Set(
        props.funds
          .filter((fund) => !isOperationalFund(fund))
          .map((fund) => fund.id),
      ),
  )
  const categoriesById = computed(
    () => new Map(props.categories.map((cat) => [cat.id, cat])),
  )

  function categoriesForFund(fundId: string): TransactionCategoryItem[] {
    if (!fundId) return []
    return props.categories.filter(
      (cat) => cat.isActive && cat.fundId === fundId,
    )
  }

  const totals = computed(() => {
    let inflow = 0
    let outflow = 0
    for (const line of lines.value) {
      const cat = categoriesById.value.get(line.categoryId)
      const amount = Number(line.plannedAmount) || 0
      if (cat?.direction === 'INFLOW') inflow += amount
      else if (cat?.direction === 'OUTFLOW') outflow += amount
    }
    return { inflow, outflow }
  })

  function resetFromProps() {
    validationError.value = null
    if (props.editing) {
      academicYearId.value = props.editing.academicYearId
      name.value = props.editing.name
      startDate.value = toDateInput(props.editing.startDate)
      endDate.value = toDateInput(props.editing.endDate)
      lines.value = props.editing.lines.length
        ? props.editing.lines.map((line) => ({
            _key: `budget-line-${nextLineSeq++}`,
            fundId: line.fundId,
            categoryId: line.categoryId,
            plannedAmount: line.plannedAmount,
            note: line.note ?? '',
          }))
        : [createEmptyLine()]
      return
    }
    academicYearId.value = findActive(props.academicYears)?.id ?? ''
    name.value = ''
    startDate.value = todayWib()
    endDate.value = todayWib()
    lines.value = [createEmptyLine()]
  }

  watch(
    [() => props.open, () => props.editing?.id],
    ([isOpen]) => {
      if (isOpen) resetFromProps()
    },
    { immediate: true },
  )

  function addLine() {
    lines.value = [...lines.value, createEmptyLine()]
  }

  function removeLine(index: number) {
    if (lines.value.length <= 1) return
    lines.value = lines.value.filter((_, idx) => idx !== index)
  }

  function updateLine(index: number, patch: Partial<BudgetLineDraft>) {
    lines.value = lines.value.map((line, idx) =>
      idx === index ? { ...line, ...patch } : line,
    )
  }

  function handleLineAmountChange(
    index: number,
    raw: string | number | null | undefined,
  ) {
    const numeric = Number(raw ?? 0)
    updateLine(index, { plannedAmount: Number.isFinite(numeric) ? numeric : 0 })
  }

  function handleSubmit() {
    const schema = createBudgetPlanSchema(() => savingsFundIds.value)
    const parsed = schema.safeParse({
      academicYearId: academicYearId.value,
      name: name.value,
      startDate: startDate.value,
      endDate: endDate.value,
      lines: lines.value,
    })
    if (!parsed.success) {
      validationError.value =
        parsed.error.issues[0]?.message ?? 'Periksa data anggaran RAPBM.'
      return
    }
    validationError.value = null
    const normalizedLines = parsed.data.lines.map((line) => ({
      fundId: line.fundId,
      categoryId: line.categoryId,
      plannedAmount: line.plannedAmount,
      note: line.note?.trim() ? line.note.trim() : null,
    }))
    if (props.editing) {
      callbacks.onUpdate(props.editing.id, {
        name: parsed.data.name,
        startDate: parsed.data.startDate,
        endDate: parsed.data.endDate,
        lines: normalizedLines,
      })
      return
    }
    callbacks.onCreate({
      academicYearId: parsed.data.academicYearId,
      name: parsed.data.name,
      startDate: parsed.data.startDate,
      endDate: parsed.data.endDate,
      lines: normalizedLines,
    })
  }

  return {
    academicYearId,
    name,
    startDate,
    endDate,
    lines,
    validationError,
    operationalFunds,
    categoriesForFund,
    totals,
    addLine,
    removeLine,
    updateLine,
    handleLineAmountChange,
    handleSubmit,
  }
}
