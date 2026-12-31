import type { Subject, SubjectGroup, SubjectOrder } from '../types'

export interface SubjectBlock {
  key: string
  sortOrder: number
  group: SubjectGroup | null
  subjects: Subject[]
}

export interface SubjectRow {
  key: string
  name: string
  code: string | null
  group: SubjectGroup | null
  subject: Subject | null
  isChild: boolean
  isFirst: boolean
  isLast: boolean
}

export type MoveDirection = -1 | 1

function bySortOrder(
  a: { sortOrder: number },
  b: { sortOrder: number },
): number {
  return a.sortOrder - b.sortOrder
}

export function buildSubjectBlocks(
  groups: SubjectGroup[],
  subjects: Subject[],
): SubjectBlock[] {
  const known = new Set(groups.map((group) => group.id))
  const grouped = groups.map((group) => ({
    key: group.id,
    sortOrder: group.sortOrder,
    group,
    subjects: subjects
      .filter((subject) => subject.groupId === group.id)
      .sort(bySortOrder),
  }))
  const single = subjects
    .filter((subject) => !subject.groupId || !known.has(subject.groupId))
    .map((subject) => ({
      key: subject.id,
      sortOrder: subject.sortOrder,
      group: null,
      subjects: [subject],
    }))
  return [...grouped, ...single].sort(bySortOrder)
}

export function filterSubjectBlocks(
  blocks: SubjectBlock[],
  search: string,
): SubjectBlock[] {
  const keyword = search.trim().toLowerCase()
  if (!keyword) return blocks
  const matches = (text: string) => text.toLowerCase().includes(keyword)
  return blocks.flatMap((block) => {
    if (block.group && matches(block.group.name)) return [block]
    const subjects = block.subjects.filter((subject) =>
      matches(`${subject.code ?? ''} ${subject.name}`),
    )
    return subjects.length > 0 ? [{ ...block, subjects }] : []
  })
}

function moveItem<T extends { key: string } | { id: string }>(
  items: T[],
  index: number,
  direction: MoveDirection,
): T[] {
  const target = index + direction
  if (index < 0 || target < 0 || target >= items.length) return items
  const next = [...items]
  next.splice(target, 0, ...next.splice(index, 1))
  return next
}

export function moveSubjectRow(
  blocks: SubjectBlock[],
  key: string,
  direction: MoveDirection,
): SubjectBlock[] {
  const position = blocks.findIndex((block) => block.key === key)
  if (position >= 0) return moveItem(blocks, position, direction)
  return blocks.map((block) => ({
    ...block,
    subjects: moveItem(
      block.subjects,
      block.subjects.findIndex((subject) => subject.id === key),
      direction,
    ),
  }))
}

export function toSubjectRows(blocks: SubjectBlock[]): SubjectRow[] {
  return blocks.flatMap(({ key, group, subjects }, position) => {
    const edges = { isFirst: position === 0, isLast: !blocks[position + 1] }
    const rows = subjects.map((subject, index) => ({
      key: subject.id,
      name: subject.name,
      code: subject.code ?? null,
      group: null,
      subject,
      isChild: group !== null,
      ...(group
        ? { isFirst: index === 0, isLast: !subjects[index + 1] }
        : edges),
    }))
    if (!group) return rows
    const head: SubjectRow = {
      key,
      name: group.name,
      code: null,
      group,
      subject: null,
      isChild: false,
      ...edges,
    }
    return [head, ...rows]
  })
}

export function toSubjectOrder(blocks: SubjectBlock[]): SubjectOrder {
  return {
    blocks: blocks.map(({ group, subjects }) => ({
      groupId: group?.id ?? null,
      subjectIds: subjects.map((subject) => subject.id),
    })),
  }
}
