import { ref, watch } from 'vue'

interface PublicMarkOptions {
  typeId: () => string
  isNewEntry: () => boolean
  isHolidayType: (typeId: string) => boolean
  setMark: (isPublic: boolean) => void
}

export function usePublicMark(options: PublicMarkOptions) {
  const isChosenByPerson = ref(false)

  watch(options.typeId, (typeId) => {
    if (!options.isNewEntry() || isChosenByPerson.value) return
    options.setMark(options.isHolidayType(typeId))
  })

  function handleMarkUpdate(isPublic: boolean) {
    isChosenByPerson.value = true
    options.setMark(isPublic)
  }

  return { isChosenByPerson, handleMarkUpdate }
}
