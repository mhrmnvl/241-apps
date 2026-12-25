<script setup lang="ts">
import { ref } from 'vue'
import { ArrowRight, Plus, Shield } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import WorkflowFormDialog from '../components/WorkflowFormDialog.vue'
import { useWorkflows } from '../composables/useWorkflows'
import type { CreateWorkflowInput } from '../types'

const { can } = useRoleGuard()
const {
  workflows,
  activeWorkflow,
  isPending,
  isFetching,
  loadError,
  refetch,
  createMutation,
} = useWorkflows()

const isFormOpen = ref(false)

async function handleCreate(payload: CreateWorkflowInput) {
  try {
    await createMutation.mutateAsync(payload)
    isFormOpen.value = false
  } catch {
    return
  }
}
</script>

<template>
  <PageCard title="Alur Persetujuan">
    <template
      v-if="can('inventory-approvals.create')"
      #actions
    >
      <Button @click="isFormOpen = true">
        <Plus class="size-4" />
        Susun Alur
      </Button>
    </template>

    <ServiceUnavailable
      v-if="loadError"
      subject="Alur persetujuan"
      :message="loadError"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <div
      v-else-if="isPending"
      class="grid gap-4 md:grid-cols-2"
    >
      <Skeleton
        v-for="i in 2"
        :key="i"
        class="h-32 w-full"
      />
    </div>

    <div
      v-else-if="workflows.length === 0"
      class="rounded-xl border border-dashed p-8 text-center"
    >
      <p class="text-sm font-medium text-foreground">
        Belum ada alur persetujuan yang terkonfigurasi.
      </p>
      <p class="mt-1 text-sm text-muted-foreground">
        Selama belum ada alur aktif, setiap pengajuan peminjaman langsung
        disetujui tanpa melewati siapa pun.
      </p>
      <Button
        v-if="can('inventory-approvals.create')"
        class="mt-4"
        @click="isFormOpen = true"
      >
        <Plus class="size-4" />
        Susun Alur
      </Button>
    </div>

    <div
      v-else
      class="grid gap-4 md:grid-cols-2"
    >
      <div
        v-for="wf in workflows"
        :key="wf.id"
        class="overflow-hidden rounded-xl border bg-card"
      >
        <div class="flex items-center justify-between border-b p-4">
          <div>
            <h3 class="text-base font-semibold text-foreground">
              {{ wf.name }}
            </h3>
            <p
              v-if="wf.description"
              class="mt-1 text-xs text-muted-foreground"
            >
              {{ wf.description }}
            </p>
          </div>
          <Badge :variant="wf.isActive ? 'default' : 'secondary'">
            {{ wf.isActive ? 'Aktif' : 'Nonaktif' }}
          </Badge>
        </div>

        <div class="p-4">
          <div class="flex flex-wrap items-center gap-2">
            <template
              v-for="(step, idx) in wf.steps"
              :key="step.id"
            >
              <div
                class="flex items-center gap-2 rounded-lg border bg-muted/40 px-3 py-2 text-xs"
              >
                <Shield class="size-3.5 text-primary" />
                <span class="font-medium">
                  Tahap {{ step.stepSequence }}:
                  {{ step.approverRoleCode }}
                </span>
                <Badge
                  variant="outline"
                  class="text-[10px]"
                >
                  {{ step.isMandatory ? 'Wajib' : 'Opsional' }}
                </Badge>
              </div>
              <ArrowRight
                v-if="idx < wf.steps.length - 1"
                class="size-4 shrink-0 text-muted-foreground"
              />
            </template>
          </div>
        </div>
      </div>
    </div>

    <template #dialogs>
      <WorkflowFormDialog
        v-model:open="isFormOpen"
        :active-workflow="activeWorkflow"
        :is-submitting="createMutation.isPending.value"
        @submit="void handleCreate($event)"
      />
    </template>
  </PageCard>
</template>
