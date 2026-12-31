import type { FormValue } from '@mts241alikhlash/ui/form'
import type { SchoolProfileFormValues } from '../types'

export type ProfileListPath =
  | 'organizations'
  | 'milestones'
  | 'graduates'
  | 'dayActivities'
  | 'letters'
  | 'facilities'
  | 'pillars'
  | 'supportWays'

export type ProfilePartPath = ProfileListPath | 'visit' | 'safetyGuides'

export interface ProfileListHelpers {
  addRow: (path: ProfileListPath, row: object) => void
  moveRow: (path: ProfileListPath, from: number, to: number) => void
  removeRow: (path: ProfileListPath, index: number) => void
  setPart: (path: ProfilePartPath, value: object) => void
}

export function moveItem<T>(list: readonly T[], from: number, to: number): T[] {
  if (to < 0 || to >= list.length) return [...list]
  const next = [...list]
  const [moved] = next.splice(from, 1)
  next.splice(to, 0, moved)
  return next
}

export function createProfileListHelpers(
  values: SchoolProfileFormValues,
  setFieldValue: (name: string, value: FormValue) => void,
): ProfileListHelpers {
  return {
    addRow(path, row) {
      setFieldValue(path, [...values[path], { ...row }])
    },
    moveRow(path, from, to) {
      setFieldValue(path, moveItem<object>(values[path], from, to))
    },
    removeRow(path, index) {
      const rows: readonly object[] = values[path]
      setFieldValue(
        path,
        rows.filter((_, place) => place !== index),
      )
    },
    setPart(path, value) {
      setFieldValue(path, value)
    },
  }
}
