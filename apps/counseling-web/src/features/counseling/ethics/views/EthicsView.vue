<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
import CounselingFilterDialog from '@/shared/components/CounselingFilterDialog.vue'
import { extractCounselingError } from '@/shared/format'
import EthicsFilterControls from '../components/EthicsFilterControls.vue'
import EthicsRuleFormDialog from '../components/EthicsRuleFormDialog.vue'
import { createEthicsColumns } from '../components/ethicsColumns'
import { useEthicsRules } from '../composables/useEthicsRules'
import type {
  CreateEthicsRuleInput,
  EthicsRule,
  UpdateEthicsRuleInput,
} from '../types'

const { can } = useRoleGuard()
const canManage = computed(() => can('counseling-ethics.manage'))
const {
  page,
  pageSize,
  search,
  severity,
  activeFilter,
  sort,
  rules,
  totalItems,
  isPending,
  isError,
  refetch,
  createMutation,
  updateMutation,
  deleteMutation,
} = useEthicsRules()

const filterOpen = ref(false)
const dialogOpen = ref(false)
const editing = ref<EthicsRule | null>(null)
const formError = ref<string | null>(null)

function openCreate() {
  editing.value = null
  formError.value = null
  dialogOpen.value = true
}

function openEdit(rule: EthicsRule) {
  editing.value = rule
  formError.value = null
  dialogOpen.value = true
}

function resetFilters() {
  severity.value = 'ALL'
  activeFilter.value = 'ALL'
}

async function handleCreate(payload: CreateEthicsRuleInput) {
  formError.value = null
  try {
    await createMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = extractCounselingError(
      error,
      'Gagal menambahkan aturan kode etik.',
    )
  }
}

async function handleUpdate(payload: {
  id: string
  data: UpdateEthicsRuleInput
}) {
  formError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    dialogOpen.value = false
  } catch (error: unknown) {
    formError.value = extractCounselingError(
      error,
      'Gagal memperbarui aturan kode etik.',
    )
  }
}

const columns = computed(() =>
  createEthicsColumns({
    canManage: canManage.value,
    onEdit: openEdit,
    onDelete: (rule) => deleteMutation.mutateAsync(rule.id),
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kode Etik Santri</CardTitle>
        <Button
          v-if="canManage"
          type="button"
          data-testid="add-ethics-button"
          @click="openCreate"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar kode etik</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil aturan kode etik.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="rules"
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          :sort="sort"
          :is-loading="isPending"
          item-label="aturan"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
          @update:sort="sort = $event"
        >
          <template #filters>
            <EthicsFilterControls
              v-model:severity="severity"
              v-model:active-filter="activeFilter"
            />
          </template>

          <template #header-right>
            <SearchInput
              v-model="search"
              placeholder="Cari kode, pasal, judul..."
              class="w-44"
            />
          </template>

          <template #mobile-filter>
            <Button
              type="button"
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter aria-hidden="true" />
              Filter
            </Button>
          </template>

          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              placeholder="Cari kode, pasal, judul..."
              class="w-full"
            />
          </template>

          <template #empty>
            <DataTableEmpty
              message="Belum ada aturan kode etik yang sesuai filter."
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <CounselingFilterDialog
      v-model:open="filterOpen"
      title="Filter Kode Etik"
      description="Saring aturan kode etik berdasarkan tingkat pelanggaran dan status aktif."
      @reset="resetFilters"
    >
      <EthicsFilterControls
        v-model:severity="severity"
        v-model:active-filter="activeFilter"
        full-width
      />
    </CounselingFilterDialog>

    <EthicsRuleFormDialog
      v-if="canManage"
      v-model:open="dialogOpen"
      :editing="editing"
      :submitting="
        createMutation.isPending.value || updateMutation.isPending.value
      "
      :error-message="formError"
      @create="handleCreate"
      @update="handleUpdate"
    />
  </div>
</template>
