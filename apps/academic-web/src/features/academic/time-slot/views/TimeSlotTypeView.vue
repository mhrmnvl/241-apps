<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { Plus } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import TimeSlotTypeFormDialog from '../components/TimeSlotTypeFormDialog.vue'
import { createTimeSlotTypeColumns } from '../components/timeSlotTypeColumns'
import { timeSlotApi } from '../api/timeSlotApi'
import type { TimeSlotType } from '../types'

const TIME_SLOT_TYPES_QUERY_KEY = ['academic', 'time-slot-types'] as const

const queryClient = useQueryClient()
const { can } = useRoleGuard()
const canRead = computed(() => can('time-slots.read'))

const query = useQuery({
  queryKey: TIME_SLOT_TYPES_QUERY_KEY,
  queryFn: () => timeSlotApi.listTypes(),
  enabled: canRead,
})

const deleteMutation = useMutation({
  mutationFn: (id: string) => timeSlotApi.removeType(id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: TIME_SLOT_TYPES_QUERY_KEY })
  },
})

const isFormOpen = ref(false)
const selectedItem = ref<TimeSlotType | null>(null)

function openCreate() {
  selectedItem.value = null
  isFormOpen.value = true
}

function openEdit(item: TimeSlotType) {
  selectedItem.value = { ...item }
  isFormOpen.value = true
}

async function handleDelete(
  item: TimeSlotType,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  try {
    await deleteMutation.mutateAsync(item.id)
    toast.success('Tipe jam berhasil dihapus.')
    closeAlert()
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal menghapus tipe jam.'))
  } finally {
    setLoading(false)
  }
}

const columns = computed(() =>
  createTimeSlotTypeColumns({
    showActions: can('time-slots.update') || can('time-slots.delete'),
    canUpdate: can('time-slots.update'),
    canDelete: can('time-slots.delete'),
    onEdit: openEdit,
    onDelete: handleDelete,
  }),
)

function handleSaved() {
  void queryClient.invalidateQueries({ queryKey: TIME_SLOT_TYPES_QUERY_KEY })
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Tipe Jam</CardTitle>
        <Button
          v-if="can('time-slots.create')"
          type="button"
          @click="openCreate"
        >
          <Plus class="size-4" />
          Tambah Tipe
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="query.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat tipe jam</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar tipe jam.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void query.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="query.data.value ?? []"
          :is-loading="query.isPending.value && canRead"
          item-label="tipe jam"
          filter-column="name"
          filter-placeholder="Cari tipe jam..."
        >
          <template #empty>
            <DataTableEmpty message="Belum ada data tipe jam terdaftar." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <TimeSlotTypeFormDialog
      v-if="can('time-slots.create') || can('time-slots.update')"
      v-model:open="isFormOpen"
      :initial-data="selectedItem"
      @success="handleSaved"
    />
  </div>
</template>
