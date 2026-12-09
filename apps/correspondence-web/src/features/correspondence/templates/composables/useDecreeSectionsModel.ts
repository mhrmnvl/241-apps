import { type ModelRef, ref } from 'vue'
import type { DecreeSections } from '../types'

export type DecreeStringListKey =
  'considering' | 'recalling' | 'noticing' | 'copies'

export type DecreeFocusTarget =
  | { kind: 'headerTitle' }
  | { kind: 'aboutTitle' }
  | { kind: 'list'; key: DecreeStringListKey; index: number }
  | { kind: 'decisionContent'; index: number }

export interface DecreeStringSectionConfig {
  key: Exclude<DecreeStringListKey, 'copies'>
  title: string
  addLabel: string
  itemLabel: string
  emptyText: string
}

export const DECREE_STRING_SECTIONS: readonly DecreeStringSectionConfig[] = [
  {
    key: 'considering',
    title: 'Menimbang',
    addLabel: 'Tambah Menimbang',
    itemLabel: 'Poin Menimbang',
    emptyText: 'Belum ada poin menimbang.',
  },
  {
    key: 'recalling',
    title: 'Mengingat',
    addLabel: 'Tambah Mengingat',
    itemLabel: 'Poin Mengingat',
    emptyText: 'Belum ada poin mengingat.',
  },
  {
    key: 'noticing',
    title: 'Memperhatikan',
    addLabel: 'Tambah Memperhatikan',
    itemLabel: 'Poin Memperhatikan',
    emptyText: 'Belum ada poin memperhatikan.',
  },
]

const ORDINALS = [
  'KESATU',
  'KEDUA',
  'KETIGA',
  'KEEMPAT',
  'KELIMA',
  'KEENAM',
  'KETUJUH',
  'KEDELAPAN',
  'KESEMBILAN',
  'KESEPULUH',
] as const

export function getDecreeStringList(
  sections: DecreeSections,
  key: DecreeStringListKey,
): string[] {
  return [...(sections[key] ?? [])]
}

export function useDecreeSectionsModel(
  model: ModelRef<DecreeSections>,
  isDisabled: () => boolean,
) {
  const focusTarget = ref<DecreeFocusTarget>({ kind: 'aboutTitle' })

  function cloneSections(next: Partial<DecreeSections>): DecreeSections {
    return {
      headerTitle: next.headerTitle ?? model.value.headerTitle,
      aboutTitle: next.aboutTitle ?? model.value.aboutTitle,
      considering: next.considering ?? [...(model.value.considering ?? [])],
      recalling: next.recalling ?? [...(model.value.recalling ?? [])],
      noticing: next.noticing ?? [...(model.value.noticing ?? [])],
      decisions:
        next.decisions ?? model.value.decisions.map((item) => ({ ...item })),
      copies: next.copies ?? [...(model.value.copies ?? [])],
    }
  }

  function updateHeaderTitle(value: string | number): void {
    model.value = cloneSections({ headerTitle: String(value) })
  }

  function updateAboutTitle(value: string | number): void {
    model.value = cloneSections({ aboutTitle: String(value) })
  }

  function addStringItem(key: DecreeStringListKey): void {
    const next = [...getDecreeStringList(model.value, key), '']
    model.value = cloneSections({ [key]: next })
    focusTarget.value = { kind: 'list', key, index: next.length - 1 }
  }

  function updateStringItem(
    key: DecreeStringListKey,
    index: number,
    value: string | number,
  ): void {
    const next = getDecreeStringList(model.value, key)
    next[index] = String(value)
    model.value = cloneSections({ [key]: next })
  }

  function removeStringItem(key: DecreeStringListKey, index: number): void {
    const next = getDecreeStringList(model.value, key).filter(
      (_, idx) => idx !== index,
    )
    model.value = cloneSections({ [key]: next })
  }

  function moveStringItem(
    key: DecreeStringListKey,
    index: number,
    direction: -1 | 1,
  ): void {
    const target = index + direction
    const items = getDecreeStringList(model.value, key)
    const current = items[index]
    const swap = items[target]
    if (current === undefined || swap === undefined) return
    items[index] = swap
    items[target] = current
    model.value = cloneSections({ [key]: items })
  }

  function nextOrdinalLabel(index: number): string {
    return ORDINALS[index] ?? `DIKTUM ${index + 1}`
  }

  function addDecision(): void {
    const next = [
      ...model.value.decisions.map((item) => ({ ...item })),
      { ordinal: nextOrdinalLabel(model.value.decisions.length), content: '' },
    ]
    model.value = cloneSections({ decisions: next })
    focusTarget.value = { kind: 'decisionContent', index: next.length - 1 }
  }

  function updateDecisionField(
    index: number,
    field: 'ordinal' | 'content',
    value: string | number,
  ): void {
    const next = model.value.decisions.map((item, idx) =>
      idx === index ? { ...item, [field]: String(value) } : { ...item },
    )
    model.value = cloneSections({ decisions: next })
  }

  function removeDecision(index: number): void {
    if (model.value.decisions.length <= 1) return
    const next = model.value.decisions
      .filter((_, idx) => idx !== index)
      .map((item) => ({ ...item }))
    model.value = cloneSections({ decisions: next })
  }

  function moveDecision(index: number, direction: -1 | 1): void {
    const target = index + direction
    const items = model.value.decisions.map((item) => ({ ...item }))
    const current = items[index]
    const swap = items[target]
    if (current === undefined || swap === undefined) return
    items[index] = swap
    items[target] = current
    model.value = cloneSections({ decisions: items })
  }

  function insertToken(token: string): void {
    if (isDisabled()) return
    const target = focusTarget.value
    if (target.kind === 'headerTitle') {
      updateHeaderTitle(`${model.value.headerTitle}${token}`)
      return
    }
    if (target.kind === 'list') {
      const existing = getDecreeStringList(model.value, target.key)[
        target.index
      ]
      if (existing !== undefined) {
        updateStringItem(target.key, target.index, `${existing}${token}`)
        return
      }
    }
    if (target.kind === 'decisionContent') {
      const existing = model.value.decisions[target.index]
      if (existing) {
        updateDecisionField(
          target.index,
          'content',
          `${existing.content}${token}`,
        )
        return
      }
    }
    updateAboutTitle(`${model.value.aboutTitle}${token}`)
  }

  return {
    focusTarget,
    updateHeaderTitle,
    updateAboutTitle,
    addStringItem,
    updateStringItem,
    removeStringItem,
    moveStringItem,
    addDecision,
    updateDecisionField,
    removeDecision,
    moveDecision,
    insertToken,
  }
}
