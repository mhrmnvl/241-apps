import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { referencesApi } from '@/features/counseling/references/api/referencesApi'
import { extractCounselingError } from '@/shared/format'
import { letterSettingsService } from '../services/letterSettingsService'
import type {
  CreateSignerInput,
  LetterAssetKind,
  UpdateLetterCounterInput,
  UpdateLetterSettingsInput,
  UpdateSignerInput,
} from '../types'

export function useLetterSettings() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()
  const counterYear = ref(Number(todayWib().slice(0, 4)) || 2026)

  const settingsQuery = useQuery({
    queryKey: ['counseling', 'letter-settings'],
    queryFn: () => letterSettingsService.getSettings(),
  })

  const signersQuery = useQuery({
    queryKey: ['counseling', 'letter-signers'],
    queryFn: () => letterSettingsService.listSigners(),
  })

  const countersQuery = useQuery({
    queryKey: ['counseling', 'letter-counters', counterYear],
    queryFn: () => letterSettingsService.getCounters(counterYear.value),
  })

  const employeesQuery = useQuery({
    queryKey: ['counseling', 'references', 'employees'],
    queryFn: () => referencesApi.listEmployees(),
    enabled: computed(() => hasPermission('counseling-dashboard.read')),
    staleTime: 5 * 60_000,
  })

  async function invalidateSettings() {
    await queryClient.invalidateQueries({
      queryKey: ['counseling', 'letter-settings'],
    })
  }

  async function invalidateSigners() {
    await queryClient.invalidateQueries({
      queryKey: ['counseling', 'letter-signers'],
    })
  }

  async function invalidateCounters() {
    await queryClient.invalidateQueries({
      queryKey: ['counseling', 'letter-counters'],
    })
  }

  const updateSettingsMutation = useMutation({
    mutationFn: (payload: UpdateLetterSettingsInput) =>
      letterSettingsService.updateSettings(payload),
    onSuccess: async () => {
      toast.success('Pengaturan kop dan format nomor surat berhasil disimpan.')
      await invalidateSettings()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal menyimpan pengaturan surat.'),
      )
    },
  })

  const uploadAssetMutation = useMutation({
    mutationFn: ({ kind, file }: { kind: LetterAssetKind; file: File }) =>
      letterSettingsService.uploadAsset(kind, file),
    onSuccess: async (_, vars) => {
      toast.success(
        vars.kind === 'LOGO'
          ? 'Logo kop surat berhasil diperbarui.'
          : 'Stempel digital surat berhasil diperbarui.',
      )
      await invalidateSettings()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal mengunggah aset surat.'))
    },
  })

  const updateCounterMutation = useMutation({
    mutationFn: (payload: UpdateLetterCounterInput) =>
      letterSettingsService.updateCounter(payload),
    onSuccess: async () => {
      toast.success('Urutan awal nomor surat berhasil diperbarui.')
      await invalidateCounters()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal memperbarui counter nomor surat.'),
      )
    },
  })

  const createSignerMutation = useMutation({
    mutationFn: (payload: CreateSignerInput) =>
      letterSettingsService.createSigner(payload),
    onSuccess: async (created) => {
      toast.success(`Penandatangan "${created.name}" berhasil ditambahkan.`)
      await invalidateSigners()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal menambahkan penandatangan.'),
      )
    },
  })

  const updateSignerMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateSignerInput }) =>
      letterSettingsService.updateSigner(id, data),
    onSuccess: async (updated) => {
      toast.success(`Penandatangan "${updated.name}" berhasil diperbarui.`)
      await invalidateSigners()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal memperbarui penandatangan.'),
      )
    },
  })

  const deleteSignerMutation = useMutation({
    mutationFn: (id: string) => letterSettingsService.deleteSigner(id),
    onSuccess: async () => {
      toast.success('Penandatangan berhasil dihapus.')
      await invalidateSigners()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menghapus penandatangan.'))
    },
  })

  const uploadSignatureMutation = useMutation({
    mutationFn: ({ id, file }: { id: string; file: File }) =>
      letterSettingsService.uploadSignerSignature(id, file),
    onSuccess: async () => {
      toast.success('Gambar tanda tangan berhasil diunggah.')
      await invalidateSigners()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal mengunggah tanda tangan.'))
    },
  })

  return {
    counterYear,
    settings: computed(() => settingsQuery.data.value ?? null),
    settingsPending: settingsQuery.isPending,
    settingsError: settingsQuery.isError,
    refetchSettings: settingsQuery.refetch,
    signers: computed(() => signersQuery.data.value ?? []),
    signersPending: signersQuery.isPending,
    signersError: signersQuery.isError,
    refetchSigners: signersQuery.refetch,
    counters: computed(() => countersQuery.data.value ?? []),
    countersPending: countersQuery.isPending,
    countersError: countersQuery.isError,
    refetchCounters: countersQuery.refetch,
    employees: computed(() => employeesQuery.data.value ?? []),
    updateSettingsMutation,
    uploadAssetMutation,
    updateCounterMutation,
    createSignerMutation,
    updateSignerMutation,
    deleteSignerMutation,
    uploadSignatureMutation,
  }
}
