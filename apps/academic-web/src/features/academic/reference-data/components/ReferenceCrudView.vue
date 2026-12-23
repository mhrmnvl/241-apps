<script
  setup
  lang="ts"
  generic="
    T extends ReferenceRecord = ReferenceRecord,
    TCreate = ReferenceFormValues,
    TUpdate = TCreate
  "
>
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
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
import type {
  ReferenceCrudConfig,
  ReferenceFormValues,
  ReferenceRecord,
} from '../types'
import { buildReferenceColumns } from './buildReferenceColumns'
import ReferenceFormDialog from './ReferenceFormDialog.vue'

const props = defineProps<{
  config: ReferenceCrudConfig<T, TCreate, TUpdate>
}>()

const queryClient = useQueryClient()
const dialogOpen = ref(false)
const editing = ref<ReferenceRecord | null>(null)
const submitting = ref(false)
const formError = ref<string | null>(null)

const query = useQuery({
  queryKey: computed(() => props.config.queryKey),
  queryFn: () => props.config.list(),
})

const createMutation = useMutation({
  mutationFn: (payload: TCreate) => props.config.create(payload),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: props.config.queryKey })
  },
})

const updateMutation = useMutation({
  mutationFn: ({ id, payload }: { id: string; payload: TUpdate }) =>
    props.config.update(id, payload),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: props.config.queryKey })
  },
})

const deleteMutation = useMutation({
  mutationFn: (id: string) => props.config.remove(id),
  onSuccess: () => {
    void queryClient.invalidateQueries({ queryKey: props.config.queryKey })
  },
})

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(item: T) {
  editing.value = item
  formError.value = null
  dialogOpen.value = true
}

async function handleSubmit(values: ReferenceFormValues) {
  submitting.value = true
  formError.value = null
  try {
    if (editing.value) {
      await updateMutation.mutateAsync({
        id: editing.value.id,
        payload: props.config.toUpdatePayload(values),
      })
      toast.success(`${props.config.entityLabel.singular} berhasil diperbarui.`)
    } else {
      await createMutation.mutateAsync(props.config.toCreatePayload(values))
      toast.success(
        `${props.config.entityLabel.singular} berhasil ditambahkan.`,
      )
    }
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(
      error,
      `Gagal menyimpan ${props.config.entityLabel.singular.toLowerCase()}.`,
    )
  } finally {
    submitting.value = false
  }
}

async function handleDelete(item: T) {
  try {
    await deleteMutation.mutateAsync(item.id)
    toast.success(`${props.config.entityLabel.singular} berhasil dihapus.`)
  } catch (error: unknown) {
    toast.error(
      readServiceError(
        error,
        `Gagal menghapus ${props.config.entityLabel.singular.toLowerCase()}.`,
      ),
    )
    throw error
  }
}

const items = computed(() => query.data.value ?? [])
const firstTextFieldKey = computed(
  () => props.config.fields.find((field) => field.kind === 'text')?.key,
)

const columns = computed(() =>
  buildReferenceColumns<T>({
    fields: props.config.fields,
    entityLabel: props.config.entityLabel,
    permissions: props.config.permissions,
    onEdit: openEdit,
    onDelete: handleDelete,
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">{{ config.entityLabel.plural }}</CardTitle>
        <Button
          v-if="config.permissions.canCreate"
          type="button"
          data-testid="reference-add-button"
          @click="openCreate"
        >
          <Plus class="size-4" />
          Tambah {{ config.entityLabel.singular }}
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="query.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>
            Gagal memuat {{ config.entityLabel.plural.toLowerCase() }}
          </AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data.</span>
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
          :data="items"
          :is-loading="query.isPending.value"
          :item-label="config.entityLabel.plural.toLowerCase()"
          :filter-column="firstTextFieldKey"
          :filter-placeholder="`Cari ${config.entityLabel.plural.toLowerCase()}...`"
        >
          <template #empty>
            <DataTableEmpty
              :message="`Belum ada data ${config.entityLabel.singular.toLowerCase()} terdaftar.`"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ReferenceFormDialog
      v-if="config.permissions.canCreate || config.permissions.canUpdate"
      v-model:open="dialogOpen"
      :editing="editing"
      :singular-label="config.entityLabel.singular"
      :fields="config.fields"
      :submitting="submitting"
      :error-message="formError"
      @submit="handleSubmit"
    />
  </div>
</template>
