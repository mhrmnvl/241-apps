<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { useForm } from '@mts241alikhlash/ui/form'
import { roleFormSchema } from '../schemas/roleSchema'
import type {
  CreateRolePayload,
  PermissionCatalogItem,
  Role,
  UpdateRolePayload,
} from '../types'
import PermissionMatrixPicker from './PermissionMatrixPicker.vue'
import RoleInfoCard from './RoleInfoCard.vue'

const props = defineProps<{
  editData: Role | null
  isSaving: boolean
  formError: string | null
  permissions: PermissionCatalogItem[]
  isLoadingPermissions: boolean
}>()

const emit = defineEmits<{
  save: [payload: CreateRolePayload | UpdateRolePayload]
  cancel: []
}>()

const isEditing = computed(() => Boolean(props.editData))
const isSystemRole = computed(() => Boolean(props.editData?.isSystem))
const permissionIds = ref<string[]>([])
const showConfirmAlert = ref(false)
const pendingPayload = ref<CreateRolePayload | UpdateRolePayload | null>(null)

const { handleSubmit, resetForm, setValues } = useForm({
  validationSchema: roleFormSchema,
  initialValues: {
    name: '',
    code: '',
    description: '',
  },
})

watch(
  () => props.editData,
  (role) => {
    resetForm({
      values: {
        name: role?.name ?? '',
        code: role?.code ?? '',
        description: role?.description ?? '',
      },
    })
    permissionIds.value = role?.permissions.map((perm) => perm.id) ?? []
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  const description = values.description?.trim() || undefined
  pendingPayload.value = isEditing.value
    ? {
        name: values.name,
        description,
        permissionIds: [...permissionIds.value],
      }
    : {
        name: values.name,
        code: values.code.toUpperCase(),
        description,
        permissionIds: [...permissionIds.value],
      }
  showConfirmAlert.value = true
})

function confirmSave() {
  if (!pendingPayload.value) return
  showConfirmAlert.value = false
  emit('save', pendingPayload.value)
}
</script>

<template>
  <form
    class="flex flex-col"
    @submit.prevent="onSubmit"
  >
    <div class="p-4 sm:p-6 space-y-6">
      <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <RoleInfoCard
          :is-editing="isEditing"
          :is-system-role="isSystemRole"
          :is-saving="isSaving"
          @code-input="(code) => setValues({ code })"
        />

        <PermissionMatrixPicker
          v-model="permissionIds"
          :permissions="permissions"
          :loading="isLoadingPermissions"
        />
      </div>

      <Alert
        v-if="formError"
        variant="destructive"
        role="alert"
      >
        <AlertCircle class="size-4" />
        <AlertTitle>Kesalahan Sistem</AlertTitle>
        <AlertDescription>{{ formError }}</AlertDescription>
      </Alert>
    </div>

    <div class="flex items-center justify-between border-t px-6 py-4">
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <Button
        type="submit"
        :disabled="isSaving || isLoadingPermissions"
      >
        <Loader2
          v-if="isSaving"
          class="size-4 animate-spin"
        />
        {{ isSaving ? 'Menyimpan...' : 'Simpan Role & Hak Akses' }}
      </Button>
    </div>
  </form>

  <AlertDialog v-model:open="showConfirmAlert">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Simpan Perubahan?</AlertDialogTitle>
        <AlertDialogDescription>
          Apakah Anda yakin ingin menyimpan perubahan pada hak akses role ini?
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="showConfirmAlert = false"
        >
          Batal
        </Button>
        <Button
          type="button"
          data-testid="confirm-save-role"
          :disabled="isSaving"
          @click="confirmSave"
        >
          {{ isSaving ? 'Menyimpan...' : 'Ya, Simpan' }}
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
