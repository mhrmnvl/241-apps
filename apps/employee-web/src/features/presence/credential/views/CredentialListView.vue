<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { refDebounced } from '@vueuse/core'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { createCredentialColumns } from '../components/credentialColumns'
import IssueCredentialDialog from '../components/IssueCredentialDialog.vue'
import RevokeCredentialDialog from '../components/RevokeCredentialDialog.vue'
import {
  useCredentialMutations,
  useCredentials,
} from '../composables/useCredentials'
import type {
  Credential,
  CredentialWithCode,
  IssueCredentialInput,
} from '../types'

const { can } = useRoleGuard()
const page = useQueryState('page', queryInt(1))
const pageSize = useQueryState('limit', queryPageSize())
const search = useQueryState('search', queryString(''))
const debouncedSearch = refDebounced(search, 300)

const queryParams = computed(() => ({
  page: page.value,
  limit: pageSize.value,
  search: debouncedSearch.value,
}))

const listQuery = useCredentials(queryParams)
const { issueMutation, revokeMutation } = useCredentialMutations()

const issueOpen = ref(false)
const lastIssued = ref<CredentialWithCode | null>(null)
const revokeOpen = ref(false)
const revokingTarget = ref<Credential | null>(null)

const items = computed(() => listQuery.data.value?.data ?? [])
const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)

function handleRequestRevoke(credential: Credential) {
  revokingTarget.value = credential
  revokeOpen.value = true
}

async function handleIssue(payload: IssueCredentialInput) {
  try {
    lastIssued.value = await issueMutation.mutateAsync(payload)
    toast.success('Kartu presensi berhasil diterbitkan.')
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menerbitkan kartu presensi.')
  }
}

async function handleConfirmRevoke(payload: { id: string; reason: string }) {
  try {
    await revokeMutation.mutateAsync({
      id: payload.id,
      body: { reason: payload.reason },
    })
    toast.success('Kartu presensi dicabut.')
    revokeOpen.value = false
    revokingTarget.value = null
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal mencabut kartu presensi.')
  }
}

function setSearch(value: string | undefined) {
  search.value = value ?? ''
  page.value = 1
}

function setPageSize(value: number) {
  pageSize.value = value
  page.value = 1
}

const tableColumns = computed(() =>
  createCredentialColumns(
    can('presence-credentials.update'),
    handleRequestRevoke,
  ),
)
</script>

<template>
  <PageCard title="Kartu Presensi">
    <template #actions>
      <Button
        v-if="can('presence-credentials.create')"
        @click="issueOpen = true"
      >
        <Plus class="h-4 w-4" />
        Terbitkan
      </Button>
    </template>

    <ServiceUnavailable
      v-if="listQuery.isError.value"
      subject="Daftar kartu presensi"
      message="Terjadi gangguan saat mengambil daftar kartu presensi."
      :retry="() => void listQuery.refetch()"
      :is-retrying="listQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :page="page"
      :page-size="pageSize"
      :columns="tableColumns"
      :data="items"
      :total-items="totalItems"
      :is-loading="listQuery.isPending.value"
      item-label="kartu presensi"
      @update:page="page = $event"
      @update:page-size="setPageSize"
    >
      <template #header-right>
        <SearchInput
          :model-value="search"
          label="Cari nama pemegang kartu"
          @update:model-value="setSearch"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada kartu presensi." />
      </template>
    </DataTable>

    <template #dialogs>
      <IssueCredentialDialog
        v-if="can('presence-credentials.create')"
        v-model:open="issueOpen"
        :is-saving="issueMutation.isPending.value"
        :last-issued="lastIssued"
        @submit="void handleIssue($event)"
        @clear-issued="lastIssued = null"
      />
      <RevokeCredentialDialog
        v-if="can('presence-credentials.update')"
        v-model:open="revokeOpen"
        :credential="revokingTarget"
        :is-saving="revokeMutation.isPending.value"
        @confirm="void handleConfirmRevoke($event)"
      />
    </template>
  </PageCard>
</template>
