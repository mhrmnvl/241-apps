import { computed, type ComputedRef } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { settingsService } from '@/features/correspondence/settings/services/settingsService'
import { outgoingService } from '../services/outgoingService'
import { downloadLetterArchiveWithToast } from './downloadArchive'
import {
  resolvePrintLetterhead,
  resolvePrintSigner,
  useLetterSnapshotAssets,
} from './useLetterSnapshotAssets'
import { queryKeys } from '@/shared/queryKeys'

export function useOutgoingPrintData(letterId: ComputedRef<string>) {
  const letterQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'outgoing-letter',
      letterId.value,
    ]),
    queryFn: () => outgoingService.getById(letterId.value),
    enabled: computed(() => Boolean(letterId.value)),
  })

  const isFrozenSnapshot = computed(() => {
    const status = letterQuery.data.value?.status
    return status === 'ISSUED' || status === 'VOIDED'
  })

  const settingQuery = useQuery({
    queryKey: queryKeys.settings,
    queryFn: () => settingsService.getSetting(),
    enabled: computed(
      () => Boolean(letterQuery.data.value) && !isFrozenSnapshot.value,
    ),
  })

  const signersQuery = useQuery({
    queryKey: queryKeys.signers,
    queryFn: () => settingsService.listSigners(true),
    enabled: computed(
      () => Boolean(letterQuery.data.value) && !isFrozenSnapshot.value,
    ),
  })

  const liveSigner = computed(() => {
    const id = letterQuery.data.value?.signerId
    if (!id) return null
    return (
      (signersQuery.data.value ?? []).find((item) => item.id === id) ?? null
    )
  })

  const assetUrls = useLetterSnapshotAssets({
    mode: 'print',
    letter: computed(() => letterQuery.data.value),
    setting: computed(() => settingQuery.data.value),
    liveSigner,
    isFrozen: isFrozenSnapshot,
  })

  const resolvedLetterhead = computed(() =>
    resolvePrintLetterhead(
      letterQuery.data.value,
      settingQuery.data.value,
      isFrozenSnapshot.value,
    ),
  )

  const resolvedSigner = computed(() =>
    resolvePrintSigner(
      letterQuery.data.value,
      liveSigner.value,
      isFrozenSnapshot.value,
    ),
  )

  return {
    letter: letterQuery.data,
    isPending: letterQuery.isPending,
    isError: letterQuery.isError,
    refetch: letterQuery.refetch,
    setting: settingQuery.data,
    liveSigner,
    resolvedLetterhead,
    resolvedSigner,
    assetUrls,
    downloadArchive: downloadLetterArchiveWithToast,
  }
}
