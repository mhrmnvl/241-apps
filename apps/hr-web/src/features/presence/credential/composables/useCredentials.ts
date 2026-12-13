import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { credentialApi } from '../api/credentialApi'
import type { IssueCredentialInput, RevokeCredentialInput } from '../types'

export const credentialKeys = {
  all: ['presence', 'credentials'] as const,
  list: (params: { page: number; limit: number; search: string }) =>
    [...credentialKeys.all, 'list', params] as const,
  printBatch: (userIds: string[]) =>
    [...credentialKeys.all, 'print', ...userIds] as const,
}

export function useCredentials(
  params: Ref<{ page: number; limit: number; search: string }>,
) {
  return useQuery({
    queryKey: computed(() => credentialKeys.list(params.value)),
    queryFn: () => credentialApi.list(params.value),
  })
}

export function useCredentialPrintBatch(userIds: Ref<string[]>) {
  return useQuery({
    queryKey: computed(() => credentialKeys.printBatch(userIds.value)),
    queryFn: () => credentialApi.printBatch(userIds.value),
    enabled: computed(() => userIds.value.length > 0),
  })
}

export function useCredentialMutations() {
  const queryClient = useQueryClient()
  const invalidate = () =>
    queryClient.invalidateQueries({ queryKey: credentialKeys.all })

  const issueMutation = useMutation({
    mutationFn: (body: IssueCredentialInput) => credentialApi.issue(body),
    onSuccess: invalidate,
  })

  const revokeMutation = useMutation({
    mutationFn: (payload: { id: string; body: RevokeCredentialInput }) =>
      credentialApi.revoke(payload.id, payload.body),
    onSuccess: invalidate,
  })

  return { issueMutation, revokeMutation }
}
