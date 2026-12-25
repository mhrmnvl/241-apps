import { computed, type ComputedRef } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { settingsService } from '@/features/correspondence/settings/services/settingsService'
import { templatesService } from '@/features/correspondence/templates/services/templatesService'
import { outgoingService } from '../services/outgoingService'
import type {
  CreateOutgoingLetterPayload,
  UpdateOutgoingLetterPayload,
} from '../types'
import { downloadLetterArchiveWithToast } from './downloadArchive'
import { useLetterSnapshotAssets } from './useLetterSnapshotAssets'

export function useOutgoingEditorData(
  letterId: ComputedRef<string | undefined>,
  selectedSignerId: ComputedRef<string | null>,
) {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canCreate = computed(() =>
    hasPermission('correspondence-letters.create'),
  )
  const canUpdate = computed(() =>
    hasPermission('correspondence-letters.update'),
  )
  const canSignDigital = computed(() =>
    hasPermission('correspondence-letters.sign-digital'),
  )

  const letterQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'outgoing-letter',
      letterId.value,
    ]),
    queryFn: () => outgoingService.getById(letterId.value ?? ''),
    enabled: computed(() => Boolean(letterId.value)),
  })

  const categoriesQuery = useQuery({
    queryKey: ['correspondence', 'categories', 'outgoing'],
    queryFn: () => templatesService.listCategories({ includeInactive: true }),
  })

  const templatesQuery = useQuery({
    queryKey: ['correspondence', 'templates', 'outgoing'],
    queryFn: () => templatesService.listTemplates({ includeInactive: true }),
  })

  const settingQuery = useQuery({
    queryKey: ['correspondence', 'settings'],
    queryFn: () => settingsService.getSetting(),
  })

  const signersQuery = useQuery({
    queryKey: ['correspondence', 'signers'],
    queryFn: () => settingsService.listSigners(true),
  })

  const contextQuery = useQuery({
    queryKey: ['correspondence', 'lookup-context'],
    queryFn: () => outgoingService.getContext(),
  })

  const isFrozenSnapshot = computed(() => {
    const status = letterQuery.data.value?.status
    return status === 'ISSUED' || status === 'VOIDED'
  })

  const activeSigner = computed(
    () =>
      (signersQuery.data.value ?? []).find(
        (item) => item.id === selectedSignerId.value,
      ) ?? null,
  )

  const assetUrls = useLetterSnapshotAssets({
    mode: 'editor',
    letter: computed(() => letterQuery.data.value),
    setting: computed(() => settingQuery.data.value),
    liveSigner: activeSigner,
    isFrozen: isFrozenSnapshot,
  })

  function invalidateAfterSave(id?: string): void {
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'outgoing-letters'],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'dashboard'],
    })
    void queryClient.invalidateQueries({
      queryKey: ['correspondence', 'categories'],
    })
    if (id) {
      void queryClient.invalidateQueries({
        queryKey: ['correspondence', 'outgoing-letter', id],
      })
    }
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateOutgoingLetterPayload) =>
      outgoingService.create(payload),
    onSuccess: (created) => {
      queryClient.setQueryData(
        ['correspondence', 'outgoing-letter', created.id],
        created,
      )
      invalidateAfterSave(created.id)
    },
  })

  const updateMutation = useMutation({
    mutationFn: (input: { id: string; payload: UpdateOutgoingLetterPayload }) =>
      outgoingService.update(input.id, input.payload),
    onSuccess: (updated) => {
      queryClient.setQueryData(
        ['correspondence', 'outgoing-letter', updated.id],
        updated,
      )
      invalidateAfterSave(updated.id)
    },
  })

  const issueMutation = useMutation({
    mutationFn: (id: string) => outgoingService.issue(id),
    onSuccess: (issued) => {
      queryClient.setQueryData(
        ['correspondence', 'outgoing-letter', issued.id],
        issued,
      )
      invalidateAfterSave(issued.id)
    },
  })

  const duplicateMutation = useMutation({
    mutationFn: (id: string) => outgoingService.duplicate(id),
    onSuccess: () => {
      invalidateAfterSave()
    },
  })

  return {
    canCreate,
    canUpdate,
    canSignDigital,
    letter: letterQuery.data,
    letterPending: letterQuery.isPending,
    letterError: letterQuery.isError,
    refetchLetter: letterQuery.refetch,
    categories: computed(() => categoriesQuery.data.value ?? []),
    templates: computed(() => templatesQuery.data.value ?? []),
    setting: settingQuery.data,
    signers: computed(() => signersQuery.data.value ?? []),
    context: contextQuery.data,
    contextDegraded: computed(
      () =>
        Boolean(contextQuery.data.value?.degraded) ||
        contextQuery.isError.value,
    ),
    assetUrls,
    createMutation,
    updateMutation,
    issueMutation,
    duplicateMutation,
    downloadArchive: downloadLetterArchiveWithToast,
  }
}
