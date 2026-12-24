<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { rolesApi } from '../api/rolesApi'
import RoleForm from '../components/RoleForm.vue'
import { useRoles } from '../composables/useRoles'
import type { CreateRolePayload, UpdateRolePayload } from '../types'
import { roleUsageWarning } from '../utils/roleUsage'
import { queryKeys } from '@/shared/queryKeys'

const route = useRoute()
const router = useRouter()
const { usageQuery, createMutation, updateMutation } = useRoles({
  loadList: false,
})

const roleId = computed(() =>
  typeof route.params.id === 'string' ? route.params.id : undefined,
)
const isEditing = computed(() => Boolean(roleId.value))
const formError = ref<string | null>(null)

const permissionsQuery = useQuery({
  queryKey: queryKeys.permissions,
  queryFn: rolesApi.listPermissions,
})

const roleQuery = useQuery({
  queryKey: queryKeys.rolesById(roleId),
  queryFn: () => rolesApi.getRoleById(roleId.value ?? ''),
  enabled: isEditing,
})

const selectedRole = computed(() =>
  isEditing.value ? (roleQuery.data.value ?? null) : null,
)

const usageWarning = computed(() => {
  const code = selectedRole.value?.code
  if (!code) return null
  const entry = (usageQuery.data.value ?? []).find(
    (item) => item.roleCode === code,
  )
  return roleUsageWarning(entry)
})

const isSaving = computed(
  () => createMutation.isPending.value || updateMutation.isPending.value,
)

async function handleSaveRole(payload: CreateRolePayload | UpdateRolePayload) {
  formError.value = null
  try {
    if (isEditing.value && roleId.value) {
      await updateMutation.mutateAsync({ id: roleId.value, data: payload })
      toast.success('Berhasil memperbarui data role')
    } else if ('code' in payload && typeof payload.code === 'string') {
      await createMutation.mutateAsync(payload)
      toast.success('Berhasil menambahkan role baru')
    }
    void router.push('/setting/role')
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan data role.')
    toast.error(formError.value)
  }
}

function handleCancel() {
  void router.push('/setting/role')
}

useBreadcrumbs(() => {
  const name = selectedRole.value?.name
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar role"
            @click="handleCancel"
          />
          <CardTitle size="lg">
            {{ isEditing ? 'Ubah Hak Akses Role' : 'Tambah Role Baru' }}
          </CardTitle>
        </div>
      </CardHeader>

      <div
        v-if="usageWarning"
        class="px-6 pt-4"
      >
        <Alert>
          <AlertDescription>{{ usageWarning }}</AlertDescription>
        </Alert>
      </div>

      <div
        v-if="isEditing && roleQuery.isPending.value"
        class="p-6 flex items-center justify-center py-20"
      >
        <span class="text-sm text-muted-foreground">
          Memuat data detail role...
        </span>
      </div>

      <RoleForm
        v-else
        :edit-data="selectedRole"
        :is-saving="isSaving"
        :form-error="formError"
        :permissions="permissionsQuery.data.value ?? []"
        :is-loading-permissions="permissionsQuery.isPending.value"
        @save="handleSaveRole"
        @cancel="handleCancel"
      />
    </Card>
  </div>
</template>
