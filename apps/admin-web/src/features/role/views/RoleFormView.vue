<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { Loader2, Save } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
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

const failedQuery = computed(() =>
  [roleQuery, permissionsQuery].find((query) => query.isLoadingError.value),
)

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
  <PageCard
    :title="isEditing ? 'Ubah Hak Akses Role' : 'Tambah Role Baru'"
    back-label="Kembali ke daftar role"
    @back="handleCancel"
  >
    <Alert v-if="usageWarning">
      <AlertDescription>{{ usageWarning }}</AlertDescription>
    </Alert>

    <div
      v-if="isEditing && roleQuery.isPending.value"
      class="grid gap-4 lg:grid-cols-2"
    >
      <Skeleton
        v-for="n in 2"
        :key="n"
        class="h-64 w-full rounded-lg"
      />
    </div>

    <ServiceUnavailable
      v-else-if="failedQuery"
      subject="Data role"
      :message="
        readServiceError(
          failedQuery.error.value,
          'Terjadi kesalahan saat mengambil data role dan hak akses.',
        )
      "
      :retry="() => void failedQuery?.refetch()"
      :is-retrying="failedQuery.isFetching.value"
    />

    <RoleForm
      v-else
      id="role-form"
      :edit-data="selectedRole"
      :is-saving="isSaving"
      :form-error="formError"
      :permissions="permissionsQuery.data.value ?? []"
      :is-loading-permissions="permissionsQuery.isPending.value"
      @save="handleSaveRole"
    />

    <template #footer>
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving"
        @click="handleCancel"
      >
        Batal
      </Button>
      <Button
        type="submit"
        form="role-form"
        :disabled="
          isSaving ||
          Boolean(failedQuery) ||
          permissionsQuery.isPending.value ||
          (isEditing && roleQuery.isPending.value)
        "
      >
        <Loader2
          v-if="isSaving"
          class="animate-spin"
        />
        <Save v-else />
        Simpan
      </Button>
    </template>
  </PageCard>
</template>
