<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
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
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Manajemen Role &amp; Hak Akses</CardTitle>
        <Button
          v-if="canCreate"
          type="button"
          @click="() => void router.push('/setting/role/create')"
        >
          <Plus class="size-4" />
          Tambah Role
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="rolesQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data role</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar role.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="() => void rolesQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
