import { computed, type Ref } from 'vue'

interface LoadQuery {
  isLoadingError: Readonly<Ref<boolean>>
  isFetching: Readonly<Ref<boolean>>
  refetch: () => void
}

export function loadFailure(...queries: LoadQuery[]): LoadQuery {
  const failed = () => queries.filter((query) => query.isLoadingError.value)
  return {
    isLoadingError: computed(() => failed().length > 0),
    isFetching: computed(() =>
      failed().some((query) => query.isFetching.value),
    ),
    refetch: () => failed().forEach((query) => query.refetch()),
  }
}
