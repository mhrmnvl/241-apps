<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { createRoleColumns } from '../components/roleColumns'
import { useRoles } from '../composables/useRoles'

const router = useRouter()
const { can } = useRoleGuard()
const { rolesQuery, usageQuery, deleteMutation } = useRoles()

const canCreate = computed(() => can('roles.create'))
const canUpdate = computed(() => can('roles.update'))
const canDelete = computed(() => can('roles.delete'))

const roles = computed(() => rolesQuery.data.value ?? [])
const usages = computed(() => usageQuery.data.value ?? [])

const columns = computed(() =>
  createRoleColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onEdit: (role) => void router.push(`/setting/role/${role.id}/edit`),
    onDelete: (role) => deleteMutation.mutateAsync(role.id),
    usageOf: (code) => usages.value.find((entry) => entry.roleCode === code),
  }),
)
</script>

<template>
  <PageCard title="Manajemen Role & Hak Akses">
    <template
      v-if="canCreate"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="() => void router.push('/setting/role/create')"
      >
        <Plus class="size-4" />
        Tambah Role
      </Button>
    </template>

    <ServiceUnavailable
      v-if="rolesQuery.isError.value"
      subject="Data role"
      :message="
        readServiceError(
          rolesQuery.error.value,
          'Terjadi kesalahan saat mengambil daftar role.',
        )
      "
      :retry="() => void rolesQuery.refetch()"
      :is-retrying="rolesQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="roles"
      :is-loading="rolesQuery.isPending.value"
      item-label="role"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada role terdaftar." />
      </template>
    </DataTable>
  </PageCard>
</template>
