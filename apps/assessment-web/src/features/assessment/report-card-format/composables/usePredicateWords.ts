import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { reportFormatApi } from '../api/reportFormatApi'
import { reportFormatKeys } from '../queryKeys'
import type { PredicateLetter } from '../types'

const LETTERS: PredicateLetter[] = ['A', 'B', 'C', 'D']

export function usePredicateWords() {
  const { data } = useQuery({
    queryKey: reportFormatKeys.settings(),
    queryFn: () => reportFormatApi.getSettings(),
  })

  const wordOf = (letter: PredicateLetter): string =>
    data.value?.conductScale.find((item) => item.letter === letter)?.label ??
    letter

  const predicateOptions = computed(() =>
    LETTERS.map((value) => ({ value, label: wordOf(value) })),
  )

  return { wordOf, predicateOptions }
}
