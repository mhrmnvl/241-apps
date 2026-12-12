<script setup lang="ts">
import { computed } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { createUserColumns } from '../components/userColumns'
import { useUsers } from '../composables/useUsers'

const {
  page,
  limit,
  roleCode,
  searchInput,
  canReadRoles,
  usersQuery,
  rolesQuery,
  setRoleFilter,
  setPage,
  setPageSize,
} = useUsers()

const availableRoles = computed(() => rolesQuery.data.value ?? [])
const users = computed(() => usersQuery.data.value?.data ?? [])
const totalItems = computed(() => usersQuery.data.value?.meta.total ?? 0)
const columns = computed(() => createUserColumns(availableRoles.value))

const roleFilterModel = computed({
  get: () => roleCode.value || 'ALL',
  set: (value: string) => setRoleFilter(value),
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kelola Pengguna</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-3 pb-4"
      >
        <div
          v-if="canReadRoles"
          class="flex flex-wrap items-center gap-3"
        >
          <Select v-model="roleFilterModel">
            <SelectTrigger class="w-full sm:w-56">
              <SelectValue placeholder="Semua Role" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua Role</SelectItem>
              <SelectItem
                v-for="role in availableRoles"
                :key="role.id"
                :value="role.code"
              >
                {{ role.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>

        <Alert
          v-if="usersQuery.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data pengguna</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar pengguna.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="() => void usersQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="users"
          :is-loading="usersQuery.isPending.value"
          :total-items="totalItems"
          :page="page"
          :page-size="limit"
          item-label="pengguna"
          @update:page="setPage"
          @update:page-size="setPageSize"
        >
          <template #header-right>
            <SearchInput
              v-model="searchInput"
              label="Cari pengguna"
            />
          </template>
          <template #empty>
            <DataTableEmpty message="Belum ada data pengguna yang sesuai." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
