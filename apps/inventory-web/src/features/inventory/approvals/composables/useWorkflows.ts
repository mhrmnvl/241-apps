import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { extractInventoryError } from '@/shared/format'
import { approvalService } from '../services/approvalService'
import { WORKFLOW_TARGET_ENTITY } from '../schemas/approvalSchemas'
import type { CreateWorkflowInput } from '../types'

export const WORKFLOWS_QUERY_KEY = ['inventory', 'workflows'] as const

export function useWorkflows() {
  const queryClient = useQueryClient()

  const listQuery = useQuery({
    queryKey: WORKFLOWS_QUERY_KEY,
    queryFn: () => approvalService.listWorkflows(),
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateWorkflowInput) =>
      approvalService.createWorkflow(payload),
    onSuccess: async () => {
      toast.success('Alur persetujuan baru berhasil disimpan.')
      await queryClient.invalidateQueries({ queryKey: WORKFLOWS_QUERY_KEY })
    },
    onError: (error: unknown) => {
      toast.error(
        extractInventoryError(error, 'Gagal menyimpan alur persetujuan.'),
      )
    },
  })

  const workflows = computed(() => listQuery.data.value ?? [])
  const activeWorkflow = computed(
    () =>
      workflows.value.find(
        (wf) => wf.isActive && wf.targetEntity === WORKFLOW_TARGET_ENTITY,
      ) ?? null,
  )
  const loadError = computed(() =>
    listQuery.isError.value
      ? extractInventoryError(
          listQuery.error.value,
          'Gagal memuat daftar alur kerja persetujuan.',
        )
      : null,
  )

  return {
    workflows,
    activeWorkflow,
    isPending: listQuery.isPending,
    loadError,
    refetch: listQuery.refetch,
    createMutation,
  }
}
