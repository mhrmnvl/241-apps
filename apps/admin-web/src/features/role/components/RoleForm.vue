<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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

defineOptions({ inheritAttrs: false })

const props = defineProps<{
  editData: Role | null
  isSaving: boolean
  formError: string | null
  permissions: PermissionCatalogItem[]
  isLoadingPermissions: boolean
}>()

const emit = defineEmits<{
  save: [payload: CreateRolePayload | UpdateRolePayload]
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
  const description = values.description?.trim() ?? ''
  pendingPayload.value = isEditing.value
    ? {
        name: values.name,
        description: description || null,
        permissionIds: [...permissionIds.value],
      }
    : {
        name: values.name,
        code: values.code.toUpperCase(),
        description: description || undefined,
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
    v-bind="$attrs"
    class="space-y-4"
    @submit.prevent="onSubmit"
  >
    <Alert
      v-if="formError"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <div class="grid gap-4 lg:grid-cols-2">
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
  </form>

  <ConfirmDialog
    v-model:open="showConfirmAlert"
    title="Simpan Perubahan?"
    description="Apakah Anda yakin ingin menyimpan perubahan pada hak akses role ini?"
    :confirm-label="isSaving ? 'Menyimpan...' : 'Ya, Simpan'"
    :busy="isSaving"
    data-testid="confirm-save-role"
    @confirm="confirmSave"
  />
</template>
