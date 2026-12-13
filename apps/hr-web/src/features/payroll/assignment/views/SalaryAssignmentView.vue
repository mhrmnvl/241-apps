<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus, Users } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  AppCombobox,
  DataTable,
  DataTableEmpty,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button, buttonVariants } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useEmployeeLookup } from '@/features/lookup/composables/useLookups'
import { notifyHrError } from '@/shared/api/errorMessage'
import { useSalaryComponents } from '../../component/composables/useSalaryComponents'
import AssignSalaryDialog from '../components/AssignSalaryDialog.vue'
import {
  createCurrentSalaryAssignmentColumns,
  createSupersededSalaryAssignmentColumns,
} from '../components/salaryAssignmentColumns'
import {
  useSalaryAssignmentMutations,
  useSalaryAssignments,
} from '../composables/useSalaryAssignments'
import type { CreateSalaryAssignmentInput, SalaryAssignment } from '../types'

const props = withDefaults(defineProps<{ initialUserId?: string }>(), {
  initialUserId: '',
})

const { can } = useRoleGuard()
const selectedUserId = ref(props.initialUserId)
const dialogOpen = ref(false)
const deleteDialogOpen = ref(false)
const deletingAssignment = ref<SalaryAssignment | null>(null)

const employeesQuery = useEmployeeLookup()
const componentsQuery = useSalaryComponents()
const assignmentsQuery = useSalaryAssignments(selectedUserId)
const { createMutation, deleteMutation } =
  useSalaryAssignmentMutations(selectedUserId)

const canUpdate = computed(() => can('payroll-salaries.update'))
const components = computed(() => componentsQuery.data.value ?? [])
const allAssignments = computed(() => assignmentsQuery.data.value ?? [])
const currentAssignments = computed(() =>
  allAssignments.value.filter((item) => item.effectiveTo === null),
)
const supersededAssignments = computed(() =>
  allAssignments.value.filter((item) => item.effectiveTo !== null),
)

const employeeOptions = computed<ComboboxOption[]>(() =>
  (employeesQuery.data.value ?? []).map((employee) => ({
    value: employee.userId,
    label: employee.name,
  })),
)

function handleRequestRemove(assignment: SalaryAssignment) {
  deletingAssignment.value = assignment
  deleteDialogOpen.value = true
}

async function handleCreate(payload: CreateSalaryAssignmentInput) {
  try {
    await createMutation.mutateAsync(payload)
    toast.success('Penetapan gaji disimpan.')
    dialogOpen.value = false
  } catch (error: unknown) {
    notifyHrError(error, 'Gagal menyimpan penetapan gaji.')
  }
}

async function confirmDelete() {
  if (!deletingAssignment.value) return
  try {
    await deleteMutation.mutateAsync(deletingAssignment.value.id)
    toast.success('Penetapan gaji dihapus.')
    deleteDialogOpen.value = false
    deletingAssignment.value = null
  } catch (error: unknown) {
    notifyHrError(error, 'Gagal menghapus penetapan gaji.')
  }
}

const currentColumns = computed(() =>
  createCurrentSalaryAssignmentColumns(canUpdate.value, handleRequestRemove),
)
const supersededColumns = computed(() =>
  createSupersededSalaryAssignmentColumns(),
)
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Gaji Pegawai</CardTitle>
        <Button
          v-if="canUpdate"
          :disabled="!selectedUserId"
          @click="dialogOpen = true"
        >
          <Plus class="h-4 w-4" />
          Tetapkan Gaji
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="w-full sm:w-70">
          <AppCombobox
            v-model="selectedUserId"
            :options="employeeOptions"
            placeholder="Pilih pegawai"
            search-placeholder="Cari nama pegawai..."
            empty-text="Pegawai tidak ditemukan."
          />
        </div>

        <div
          v-if="!selectedUserId"
          class="rounded-xl border border-dashed p-12 text-center text-sm text-muted-foreground"
        >
          <Users class="mx-auto mb-2 h-8 w-8 text-muted-foreground/60" />
          <p class="font-medium text-foreground">Pilih Pegawai</p>
          <p class="mt-1 text-xs text-muted-foreground">
            Pilih pegawai di atas untuk melihat dan mengelola rincian gaji.
          </p>
        </div>

        <template v-else>
          <DataTable
            :columns="currentColumns"
            :data="currentAssignments"
            :is-loading="assignmentsQuery.isPending.value"
            hide-pagination
            hide-per-page
            item-label="komponen gaji"
          >
            <template #empty>
              <DataTableEmpty message="Belum ada penetapan gaji aktif." />
            </template>
          </DataTable>

          <div
            v-if="supersededAssignments.length > 0"
            class="space-y-3 border-t pt-4"
          >
            <h2
              class="text-base font-semibold tracking-tight text-muted-foreground"
            >
              Riwayat Penetapan Sebelumnya
            </h2>
            <DataTable
              :columns="supersededColumns"
              :data="supersededAssignments"
              :is-loading="assignmentsQuery.isPending.value"
              hide-pagination
              hide-per-page
              item-label="riwayat gaji"
            />
          </div>
        </template>

        <AssignSalaryDialog
          v-if="canUpdate"
          v-model:open="dialogOpen"
          :user-id="selectedUserId"
          :components="components"
          :is-saving="createMutation.isPending.value"
          @submit="handleCreate"
        />

        <AlertDialog v-model:open="deleteDialogOpen">
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Hapus Penetapan Gaji?</AlertDialogTitle>
              <AlertDialogDescription>
                Apakah Anda yakin ingin menghapus penetapan komponen "<span
                  class="font-medium text-foreground"
                  >{{ deletingAssignment?.component.name }}</span
                >"? Riwayat penetapan sebelumnya akan tetap tersimpan.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Batal</AlertDialogCancel>
              <AlertDialogAction
                :class="buttonVariants({ variant: 'destructive' })"
                @click="confirmDelete"
              >
                Hapus
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </CardContent>
    </Card>
  </div>
</template>
