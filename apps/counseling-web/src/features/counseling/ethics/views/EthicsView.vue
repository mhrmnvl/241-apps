<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Filter, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  FilterDialog,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
    formError.value = readServiceError(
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
    formError.value = readServiceError(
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
  <PageCard title="Kode Etik Santri">
    <template #actions>
      <Button
        v-if="canManage"
        type="button"
        data-testid="add-ethics-button"
        @click="openCreate"
      >
        <Plus aria-hidden="true" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Daftar kode etik"
      message="Terjadi kesalahan saat mengambil aturan kode etik."
      :retry="() => void refetch()"
    />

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

    <template #dialogs>
      <FilterDialog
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
      </FilterDialog>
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
    </template>
  </PageCard>
</template>
