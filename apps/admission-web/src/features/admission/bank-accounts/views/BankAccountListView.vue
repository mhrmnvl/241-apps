<script setup lang="ts">
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { computed, ref, useId } from 'vue'
import { extractAdmissionError } from '@/shared/error'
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
    ? extractAdmissionError(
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
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Rekening Bank</h1>
        <p class="text-sm text-muted-foreground">
          Daftar rekening tujuan pembayaran biaya pendaftaran.
        </p>
      </div>
      <Button
        v-if="canCreate"
        @click="
          () => {
            editing = null
            isFormOpen = true
          }
        "
      >
        <Plus class="size-4" />
        Tambah Rekening
      </Button>
    </div>

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="accountsQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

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
          class="w-36"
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
          class="sm:w-44"
          label="Cari rekening"
          @update:model-value="search = $event ?? ''"
        />
      </template>
    </DataTable>

    <BankAccountFormDialog
      v-model:open="isFormOpen"
      :account="editing"
      :is-saving="isSaving"
      @save="handleSave"
    />

    <AlertDialog
      :open="pendingDelete !== null"
      @update:open="!$event && (pendingDelete = null)"
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus rekening?</AlertDialogTitle>
          <AlertDialogDescription>
            Rekening {{ pendingDelete?.bankName }} ({{
              pendingDelete?.accountNumber
            }}) akan dihapus permanen.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel :disabled="isDeleting">Batal</AlertDialogCancel>
          <AlertDialogAction
            :disabled="isDeleting"
            @click="confirmDelete"
          >
            Hapus
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
