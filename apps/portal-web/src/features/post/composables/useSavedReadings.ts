import { ref } from 'vue'
import {
  packText,
  readSavedList,
  saveList,
  unpackText,
} from '@/shared/utils/savedList'

const STORAGE_KEY = 'portal-readings'
const MOST_READINGS = 20
const OWN_PATH = /^\/[a-z]+\/[^/|]+$/

function readReadings() {
  return readSavedList(STORAGE_KEY).flatMap((item) => {
    const [path = '', title = ''] = item.split('|')
    return OWN_PATH.test(path) ? [{ path, title: unpackText(title) }] : []
  })
}

export function useSavedReadings() {
  const readings = ref(readReadings())

  function isSaved(path: string): boolean {
    return readings.value.some((reading) => reading.path === path)
  }

  function toggle(path: string, title: string) {
    const stored = readReadings()
    const others = stored.filter((reading) => reading.path !== path)
    readings.value = isSaved(path)
      ? others
      : [{ path, title }, ...others].slice(0, MOST_READINGS)
    saveList(
      STORAGE_KEY,
      readings.value.map((item) => `${item.path}|${packText(item.title)}`),
    )
  }

  return { readings, isSaved, toggle }
}
