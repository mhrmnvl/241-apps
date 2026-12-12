import { useQuery } from '@tanstack/vue-query'
import { computed, type Ref } from 'vue'
import { admissionKeys } from '../../shared/queryKeys'
import { getDocumentReviewQueue } from '../api/documentReviewApi'
import type { DocumentReviewQueueQuery } from '../types'

export function useDocumentReviewList(params: Ref<DocumentReviewQueueQuery>) {
  return useQuery({
    queryKey: computed(() =>
      admissionKeys.documentReviews.queue({
        tab: params.value.tab,
        search: params.value.search,
        waveId: params.value.waveId,
        page: params.value.page,
        limit: params.value.limit,
      }),
    ),
    queryFn: () => getDocumentReviewQueue(params.value),
  })
}
