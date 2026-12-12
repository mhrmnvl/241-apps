<script setup lang="ts">
import { computed, watch } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import {
  FloatingField,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Switch } from '@mts241alikhlash/ui/switch'
import StatusSystemKeyField from './StatusSystemKeyField.vue'
import {
  buildStatusCreatePayload,
  buildStatusUpdatePayload,
  STATUS_NONE_VALUE,
  statusFormSchema,
  statusProtectionState,
} from '../schemas/referenceSchemas'
import type {
  CreateStatusInput,
  InventoryStatus,
  UpdateStatusInput,
} from '../types'

const props = defineProps<{
  open: boolean
  item: InventoryStatus | null
  isSaving: boolean
  existingStatuses: InventoryStatus[]
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateStatusInput]
  update: [payload: { id: string; data: UpdateStatusInput }]
}>()

const isEdit = computed(() => props.item !== null)
const protection = computed(() => statusProtectionState(props.item))

const { handleSubmit, resetForm } = useForm({
  validationSchema: statusFormSchema,
  initialValues: {
    code: '',
    name: '',
    allowTransactions: true,
    systemKey: STATUS_NONE_VALUE,
  },
})

watch(
  () => [props.open, props.item] as const,
  ([isOpen, item]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: item?.code ?? '',
        name: item?.name ?? '',
        allowTransactions: item?.allowTransactions ?? true,
        systemKey: item?.systemKey ?? STATUS_NONE_VALUE,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (props.item) {
    emit('update', {
      id: props.item.id,
      data: buildStatusUpdatePayload(values, props.item),
    })
    return
  }
  emit('create', buildStatusCreatePayload(values))
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEdit ? 'Ubah Status Aset' : 'Tambah Status Aset' }}
        </DialogTitle>
        <DialogDescription>Isi nama status aset.</DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode Status"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving || isEdit"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama Status"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </FloatingField>

          <StatusSystemKeyField
            :existing-statuses="existingStatuses"
            :current-id="item?.id"
            :disabled="isSaving"
            :locked="protection.systemKeyLocked"
          />

          <FormField
            v-slot="{ value, handleChange }"
            name="allowTransactions"
          >
            <FormItem
              class="flex flex-row items-center justify-between rounded-lg border p-4 shadow-sm"
            >
              <div class="space-y-0.5">
                <FormLabel class="text-sm font-medium">
                  Bisa Ditransaksikan / Dipinjam
                </FormLabel>
                <p class="text-xs text-muted-foreground">
                  {{
                    protection.allowTransactionsLocked
                      ? 'Status peminjaman sistem tidak boleh mengizinkan transaksi baru.'
                      : 'Aktifkan jika aset dengan status ini diperbolehkan untuk dipinjam.'
                  }}
                </p>
              </div>
              <FormControl>
                <Switch
                  :model-value="Boolean(value)"
                  :disabled="isSaving || protection.allowTransactionsLocked"
                  @update:model-value="handleChange"
                />
              </FormControl>
            </FormItem>
          </FormField>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSaving"
          >
            {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
