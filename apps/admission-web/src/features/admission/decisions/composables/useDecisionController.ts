import { refusalSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { computed, ref, type Ref } from 'vue'
import type {
  AcceptManySummary,
  DecisionActionKind,
  DecisionRowDto,
} from '../types'
import type { useDecisionList } from './useDecisionList'

type DecisionService = ReturnType<typeof useDecisionList>

export function useDecisionController(
  rows: Ref<DecisionRowDto[]>,
  service: DecisionService,
) {
  const selected = ref<string[]>([])
  const actionKind = ref<DecisionActionKind | null>(null)
  const actionRow = ref<DecisionRowDto | null>(null)
  const manyResult = ref<AcceptManySummary | null>(null)

  const allSelected = computed(
    () =>
      rows.value.length > 0 &&
      rows.value.every((row) => selected.value.includes(row.applicationId)),
  )

  function resetSelection(): void {
    selected.value = []
    manyResult.value = null
  }

  function toggleRow(applicationId: string, checked: boolean): void {
    selected.value = checked
      ? [...new Set([...selected.value, applicationId])]
      : selected.value.filter((id) => id !== applicationId)
  }

  function toggleAll(checked: boolean): void {
    selected.value = checked ? rows.value.map((row) => row.applicationId) : []
  }

  function openAction(
    kind: DecisionActionKind,
    row: DecisionRowDto | null = null,
  ): void {
    actionKind.value = kind
    actionRow.value = row
  }

  function closeAction(): void {
    actionKind.value = null
    actionRow.value = null
  }

  async function confirmAction(text: string): Promise<void> {
    const kind = actionKind.value
    if (!kind) return
    const id = actionRow.value?.applicationId ?? ''
    if (kind === 'accept-many') {
      const names = new Map(
        rows.value.map((row) => [row.applicationId, row.applicantName]),
      )
      const response = await service.acceptMany(selected.value, text)
      if (!response) return
      selected.value = []
      manyResult.value = {
        accepted: response.results.filter((item) => item.outcome === 'ACCEPTED')
          .length,
        skipped: response.results
          .filter((item) => item.outcome !== 'ACCEPTED')
          .map((item) => ({
            name: names.get(item.applicationId) ?? item.applicationId,
            reason: item.refusal
              ? refusalSentence(item.refusal)
              : 'Dilewati',
          })),
      }
      actionKind.value = null
      return
    }
    const ok =
      kind === 'accept'
        ? await service.accept(id, text)
        : kind === 'reject'
          ? await service.reject(id, text)
          : kind === 'cancel-acceptance'
            ? await service.cancelAccept(id, text)
            : await service.cancelReject(id, text)
    if (ok) {
      closeAction()
      manyResult.value = null
    }
  }

  return {
    selected,
    actionKind,
    actionRow,
    manyResult,
    allSelected,
    resetSelection,
    toggleRow,
    toggleAll,
    openAction,
    closeAction,
    confirmAction,
  }
}
