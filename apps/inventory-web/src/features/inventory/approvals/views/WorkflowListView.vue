<script setup lang="ts">
import { ref } from 'vue'
import { ArrowRight, Plus, Shield } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import WorkflowFormDialog from '../components/WorkflowFormDialog.vue'
import { useWorkflows } from '../composables/useWorkflows'
import type { CreateWorkflowInput } from '../types'

const { can } = useRoleGuard()
const {
  workflows,
  activeWorkflow,
  isPending,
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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div>
          <CardTitle size="lg">Alur Kerja Persetujuan (Workflow)</CardTitle>
          <p class="mt-1 text-sm text-muted-foreground">
            Konfigurasi persetujuan berjenjang untuk peminjaman aset logistik
            sekolah.
          </p>
        </div>
        <Button
          v-if="can('inventory-approvals.create')"
          size="sm"
          @click="isFormOpen = true"
        >
          <Plus class="size-4" />
          Susun Alur
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Alur Kerja</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ loadError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

          <div
            v-if="isPending"
            class="py-8 text-center text-sm text-muted-foreground"
          >
            Memuat alur kerja...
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
            class="grid gap-6 md:grid-cols-2"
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
                        Step {{ step.stepSequence }}:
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
        </div>
      </CardContent>
    </Card>

    <WorkflowFormDialog
      v-model:open="isFormOpen"
      :active-workflow="activeWorkflow"
      :is-submitting="createMutation.isPending.value"
      @submit="void handleCreate($event)"
    />
  </div>
</template>
