import { keepPreviousData, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed, ref, shallowRef, useTemplateRef, watch } from 'vue'

let newestRequest = 0

interface KindPage<K, T> {
  data: T[]
  meta: { total: number; page: number; counts: { kind: K; total: number }[] }
}

interface KindPagesOptions<K, T> {
  queryKey: readonly string[]
  kinds: readonly [K, ...K[]]
  samples: T[]
  load: (kind: K, page: number) => Promise<KindPage<K, T>>
}

export function useKindPages<K extends string, T extends { kind: K }>({
  queryKey,
  kinds,
  samples,
  load,
}: KindPagesOptions<K, T>) {
  const queryClient = useQueryClient()
  const picked = ref<string>(kinds[0])
  const askedPage = ref(1)
  const paper = useTemplateRef<HTMLElement>('paper')
  const paperHeight = ref(0)
  const totals = shallowRef(new Map<K, number>())
  let acceptedRequest = 0

  const pageOf = (kind: K, page: number) => ({
    queryKey: [...queryKey, 'public', kind, page],
    queryFn: async () => {
      const request = ++newestRequest
      return { kind, request, ...(await load(kind, page)) }
    },
    staleTime: 60_000,
  })

  const first = useQuery(pageOf(kinds[0], 1))
  function accept(answer: KindPage<K, T> & { request: number }) {
    if (answer.request <= acceptedRequest) return
    acceptedRequest = answer.request
    totals.value = new Map(
      answer.meta.counts.map(({ kind, total }) => [kind, total]),
    )
  }
  const filled = computed(() => kinds.filter((kind) => totals.value.get(kind)))
  const isSample = computed(
    () => first.isSuccess.value && filled.value.length === 0,
  )
  const shownKinds = computed(() =>
    filled.value.length > 0 ? filled.value : kinds,
  )
  const kind = computed(
    () =>
      shownKinds.value.find((item) => item === picked.value) ??
      shownKinds.value[0] ??
      kinds[0],
  )
  const total = computed(() => totals.value.get(kind.value) ?? 0)
  const page = computed(() =>
    Math.min(askedPage.value, Math.max(total.value, 1)),
  )
  const hasPages = computed(() => first.isSuccess.value && !isSample.value)

  const current = useQuery(
    computed(() => ({
      ...pageOf(kind.value, page.value),
      enabled: hasPages.value,
      placeholderData: keepPreviousData,
    })),
  )
  const item = computed(() =>
    isSample.value
      ? samples.find((sample) => sample.kind === kind.value)
      : current.data.value?.data[0],
  )

  const count = computed(() => {
    const answer = current.data.value
    const shown = answer?.data[0]
    const totalShown = shown ? (totals.value.get(shown.kind) ?? 0) : 0
    return totalShown > 1 ? `${answer?.meta.page} dari ${totalShown}` : ''
  })
  const pageAfter = (step: number) =>
    ((page.value - 1 + step + total.value) % total.value) + 1

  watch(
    [kind, page, total],
    () => {
      if (total.value < 2) return
      void queryClient.prefetchQuery(pageOf(kind.value, pageAfter(1)))
    },
    { immediate: true },
  )

  watch(
    first.data,
    (answer) => {
      if (answer && (!acceptedRequest || isSample.value)) accept(answer)
    },
    { immediate: true },
  )

  watch(
    current.data,
    (answer) => {
      if (
        !answer ||
        current.isPlaceholderData.value ||
        answer.kind !== kind.value ||
        answer.meta.page !== page.value
      )
        return

      if (!answer.data.length && answer.request < acceptedRequest) {
        void current.refetch()
        return
      }

      const previousKind = kind.value
      accept(answer)
      askedPage.value = kind.value === previousKind ? page.value : 1
    },
    { immediate: true },
  )

  function choose(next: K) {
    picked.value = next
    askedPage.value = 1
    paperHeight.value = 0
  }

  function move(step: number) {
    if (total.value < 2) return
    if (paper.value && !paper.value.querySelector('[aria-expanded="true"]')) {
      paperHeight.value = Math.max(paperHeight.value, paper.value.offsetHeight)
    }
    askedPage.value = pageAfter(step)
  }

  return {
    shownKinds,
    kind,
    item,
    count,
    total,
    paperHeight: computed(() =>
      paperHeight.value ? `${paperHeight.value}px` : undefined,
    ),
    isSample,
    hasFailed: first.isLoadingError,
    hasPageFailed: current.isLoadingError,
    choose,
    move,
    retry: () => void first.refetch(),
    retryPage: () => void current.refetch(),
  }
}
