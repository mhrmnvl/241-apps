<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  FilterDialog,
  SearchInput,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { computed, ref, useId } from 'vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import { buildBankAccountColumns } from '../components/BankAccountColumns'
import BankAccountFormDialog from '../components/BankAccountFormDialog.vue'
import { useBankAccountList } from '../composables/useBankAccountList'
import type { BankAccountDto, BankAccountFormPayload } from '../types'

const { can } = useRoleGuard()
const canCreate = computed(() => can('admission-bank-accounts.create'))
const canUpdate = computed(() => can('admission-bank-accounts.update'))
const canDelete = computed(() => can('admission-bank-accounts.delete'))

const { accountsQuery, saveAccount, isSaving, removeAccount, isDeleting } =
  useBankAccountList()

const search = ref('')
const statusFilter = ref('ALL')
const statusId = useId()
const filterOpen = ref(false)
const activeFilterCount = computed(() => (statusFilter.value !== 'ALL' ? 1 : 0))
const isFormOpen = ref(false)
const editing = ref<BankAccountDto | null>(null)
const pendingDelete = ref<BankAccountDto | null>(null)

const filteredAccounts = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return (accountsQuery.data.value ?? []).filter(
    (account) =>
      (statusFilter.value === 'ALL' ||
        String(account.isActive) === statusFilter.value) &&
      (!keyword ||
        [account.bankName, account.accountNumber, account.accountHolder].some(
          (val) => val.toLocaleLowerCase('id').includes(keyword),
        )),
  )
})

const columns = computed(() =>
  buildBankAccountColumns({
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onEdit: (account) => {
      editing.value = account
      isFormOpen.value = true
    },
    onDelete: (account) => {
      pendingDelete.value = account
    },
  }),
)

const loadError = computed(() =>
  accountsQuery.isError.value
    ? readServiceError(
        accountsQuery.error.value,
        'Gagal memuat daftar rekening.',
      )
    : null,
)

async function handleSave(payload: BankAccountFormPayload): Promise<void> {
  await saveAccount(editing.value?.id ?? null, payload)
  isFormOpen.value = false
}

async function confirmDelete(): Promise<void> {
  if (!pendingDelete.value) return
  await removeAccount(pendingDelete.value.id)
  pendingDelete.value = null
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Rekening Bank</CardTitle>
        <Button
          v-if="canCreate"
          class="shrink-0"
          @click="((editing = null), (isFormOpen = true))"
        >
          <Plus class="size-4" />
          Tambah Rekening
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="accountsQuery.refetch()"
        />
        <DataTable
          v-else
          :columns="columns"
          :data="filteredAccounts"
          :is-loading="accountsQuery.isLoading.value"
          hide-pagination
          mobile="cards"
          item-label="rekening"
        >
          <template #filters>
            <FloatingLabelField
              label="Status"
              :for="statusId"
              class="w-fit min-w-28"
              floating
            >
              <Select v-model="statusFilter">
                <SelectTrigger
                  :id="statusId"
                  class="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="ALL">Semua</SelectItem>
                  <SelectItem value="true">Aktif</SelectItem>
                  <SelectItem value="false">Nonaktif</SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>
          </template>
          <template #header-right>
            <SearchInput
              :model-value="search"
              class="sm:w-48"
              label="Cari rekening"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              :model-value="search"
              class="w-full"
              label="Cari rekening"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-filter>
            <AdmissionMobileFilterButton
              :active-count="activeFilterCount"
              @click="filterOpen = true"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <FilterDialog
      v-model:open="filterOpen"
      title="Filter Rekening"
      description="Saring rekening berdasarkan status aktif."
      @reset="statusFilter = 'ALL'"
    >
      <FloatingLabelField
        label="Status"
        :for="`${statusId}-m`"
        class="w-full"
        floating
      >
        <Select v-model="statusFilter">
          <SelectTrigger
            :id="`${statusId}-m`"
            class="w-full"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua</SelectItem>
            <SelectItem value="true">Aktif</SelectItem>
            <SelectItem value="false">Nonaktif</SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
    </FilterDialog>

    <BankAccountFormDialog
      v-model:open="isFormOpen"
      :account="editing"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <ConfirmDialog
      :open="pendingDelete !== null"
      title="Hapus rekening?"
      :description="`Rekening ${pendingDelete?.bankName ?? ''} (${pendingDelete?.accountNumber ?? ''}) akan dihapus permanen.`"
      confirm-label="Hapus"
      destructive
      :busy="isDeleting"
      @update:open="!$event && (pendingDelete = null)"
      @confirm="confirmDelete"
    />
  </div>
</template>
