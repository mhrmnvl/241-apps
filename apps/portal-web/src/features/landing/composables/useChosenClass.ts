import { computed, ref, toValue, type MaybeRefOrGetter } from 'vue'
import {
  packText,
  readSavedList,
  saveList,
  unpackText,
} from '@/shared/utils/savedList'
import type { ClassTimetable } from '../types'

const STORAGE_KEY = 'portal-class'

export function useChosenClass(timetable: MaybeRefOrGetter<ClassTimetable[]>) {
  const chosenName = ref(unpackText(readSavedList(STORAGE_KEY)[0] ?? ''))
  const classNames = computed(() =>
    toValue(timetable).map(({ classroomName }) => classroomName),
  )
  const classroom = computed(
    () =>
      toValue(timetable).find(
        ({ classroomName }) => classroomName === chosenName.value,
      ) ?? toValue(timetable)[0],
  )

  function choose(name: string) {
    chosenName.value = name
    saveList(STORAGE_KEY, [packText(name)])
  }

  return { classNames, classroom, choose }
}
