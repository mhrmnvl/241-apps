import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { agendaApi } from '../api/agendaApi'
import type {
  AgendaListQuery,
  AgendaVersionInput,
  CreateAgendaInput,
  PublicAgendaListQuery,
  PublishAgendaInput,
  UpdateAgendaInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const AGENDA_KEY = ['portal', 'agenda'] as const
export const PUBLIC_AGENDA_KEY = ['portal', 'public-agenda'] as const

async function invalidateAgendaQueries(
  queryClient: ReturnType<typeof useQueryClient>,
) {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: AGENDA_KEY }),
    queryClient.invalidateQueries({ queryKey: PUBLIC_AGENDA_KEY }),
    queryClient.invalidateQueries({ queryKey: queryKeys.homepage }),
  ])
}

export function useAgendasListQuery(query: MaybeRefOrGetter<AgendaListQuery>) {
  const params = computed(() => toValue(query))
  return useQuery({
    queryKey: computed(() => [...AGENDA_KEY, 'list', params.value] as const),
    queryFn: () => agendaApi.list(params.value),
  })
}

export function useAgendaDetailQuery(id: MaybeRefOrGetter<string | null>) {
  const agendaId = computed(() => toValue(id))
  return useQuery({
    queryKey: computed(
      () => [...AGENDA_KEY, 'detail', agendaId.value] as const,
    ),
    queryFn: () => agendaApi.get(agendaId.value ?? ''),
    enabled: computed(() => Boolean(agendaId.value)),
  })
}

export function usePublicAgendasQuery(
  query: MaybeRefOrGetter<PublicAgendaListQuery>,
) {
  const params = computed(() => toValue(query))
  return useQuery({
    queryKey: computed(
      () => [...PUBLIC_AGENDA_KEY, 'list', params.value] as const,
    ),
    queryFn: () => agendaApi.listPublic(params.value),
    staleTime: 30_000,
  })
}

export function usePublicAgendaDetailQuery(slug: MaybeRefOrGetter<string>) {
  const slugVal = computed(() => toValue(slug))
  return useQuery({
    queryKey: computed(
      () => [...PUBLIC_AGENDA_KEY, 'detail', slugVal.value] as const,
    ),
    queryFn: () => agendaApi.getPublicBySlug(slugVal.value),
    enabled: computed(() => slugVal.value.length > 0),
    retry: false,
    staleTime: 30_000,
  })
}

export function useAgendaMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreateAgendaInput) => agendaApi.create(body),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda disimpan.')
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: UpdateAgendaInput }) =>
      agendaApi.update(id, body),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda diperbarui.')
    },
  })

  const publishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: PublishAgendaInput }) =>
      agendaApi.publish(id, body),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda diterbitkan.')
    },
  })

  const unpublishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: AgendaVersionInput }) =>
      agendaApi.unpublish(id, body),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda dikembalikan ke draf.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menarik agenda.'))
    },
  })

  const archiveMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: AgendaVersionInput }) =>
      agendaApi.archive(id, body),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda diarsipkan.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal mengarsipkan agenda.'))
    },
  })

  const restoreMutation = useMutation({
    mutationFn: (id: string) => agendaApi.restore(id),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda dipulihkan.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal memulihkan agenda.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => agendaApi.remove(id),
    onSuccess: async () => {
      await invalidateAgendaQueries(queryClient)
      toast.success('Agenda dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus agenda.'))
    },
  })

  return {
    createMutation,
    updateMutation,
    publishMutation,
    unpublishMutation,
    archiveMutation,
    restoreMutation,
    deleteMutation,
  }
}
