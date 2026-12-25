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
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard :title="config.entityLabel.plural">
    <template
      v-if="config.permissions.canCreate"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        data-testid="reference-add-button"
        @click="openCreate"
      >
        <Plus class="size-4" />
        Tambah {{ config.entityLabel.singular }}
      </Button>
    </template>

    <ServiceUnavailable
      v-if="query.isError.value"
      :subject="config.entityLabel.plural"
      message="Terjadi kesalahan saat mengambil data."
      :retry="() => void query.refetch()"
      :is-retrying="query.isFetching.value"
    />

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

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
