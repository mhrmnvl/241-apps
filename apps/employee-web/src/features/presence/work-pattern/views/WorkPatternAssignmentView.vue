<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import AssignWorkPatternDialog from '../components/AssignWorkPatternDialog.vue'
import {
  createCurrentAssignmentColumns,
  createHistoryAssignmentColumns,
} from '../components/workPatternAssignmentColumns'
import {
  useWorkPatternAssignments,
  useWorkPatternMutations,
  useWorkPatterns,
} from '../composables/useWorkPatterns'
import type { CreateWorkPatternAssignmentInput } from '../types'

const { can } = useRoleGuard()
const dialogOpen = ref(false)
const patternsQuery = useWorkPatterns()
const assignmentsQuery = useWorkPatternAssignments()
const { createAssignmentMutation } = useWorkPatternMutations()

const patterns = computed(() => patternsQuery.data.value ?? [])
const assignments = computed(() => assignmentsQuery.data.value ?? [])
const currentAssignments = computed(() =>
  assignments.value.filter((item) => item.effectiveTo === null),
)
const historyAssignments = computed(() =>
  assignments.value.filter((item) => item.effectiveTo !== null),
)

const currentColumns = createCurrentAssignmentColumns()
const historyColumns = createHistoryAssignmentColumns()

async function handleAssign(payload: CreateWorkPatternAssignmentInput) {
  try {
    await createAssignmentMutation.mutateAsync(payload)
    toast.success('Penetapan pola kerja disimpan.')
    dialogOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menetapkan pola kerja.')
  }
}
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Penetapan Pola Kerja</CardTitle>
        <Button
          v-if="can('work-patterns.create')"
          @click="dialogOpen = true"
        >
          <Plus class="h-4 w-4" />
          Tetapkan Pola Kerja
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <DataTable
          :columns="currentColumns"
          :data="currentAssignments"
          :is-loading="assignmentsQuery.isPending.value"
          item-label="penetapan pola kerja"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada penetapan pola kerja aktif." />
          </template>
        </DataTable>

        <div
          v-if="historyAssignments.length > 0"
          class="space-y-3 border-t pt-4"
        >
          <h2
            class="text-base font-semibold tracking-tight text-muted-foreground"
          >
            Riwayat Penetapan Sebelumnya
          </h2>
          <DataTable
            :columns="historyColumns"
            :data="historyAssignments"
            :is-loading="assignmentsQuery.isPending.value"
            item-label="riwayat pola kerja"
          />
        </div>

        <AssignWorkPatternDialog
          v-if="can('work-patterns.create')"
          v-model:open="dialogOpen"
          :patterns="patterns"
          :is-saving="createAssignmentMutation.isPending.value"
          @submit="void handleAssign($event)"
        />
      </CardContent>
    </Card>
  </div>
</template>
