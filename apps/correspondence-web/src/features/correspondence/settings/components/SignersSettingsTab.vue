<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { CorrespondenceSigner } from '../types'
import { createSignerColumns } from './signerColumns'

const props = defineProps<{
  signers: CorrespondenceSigner[]
  isLoading: boolean
  isError: boolean
  canManage: boolean
  deleteSigner: (signer: CorrespondenceSigner) => Promise<void>
}>()

const emit = defineEmits<{
  add: []
  edit: [signer: CorrespondenceSigner]
  setDefault: [signer: CorrespondenceSigner]
  toggleActive: [signer: CorrespondenceSigner]
  retry: []
}>()

const search = ref('')

const filteredSigners = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  if (!keyword) return props.signers
  return props.signers.filter(
    (item) =>
      item.name.toLocaleLowerCase('id').includes(keyword) ||
      item.title.toLocaleLowerCase('id').includes(keyword) ||
      (item.nip ?? '').toLocaleLowerCase('id').includes(keyword),
  )
})

const columns = computed(() =>
  createSignerColumns({
    canManage: props.canManage,
    onEdit: (signer) => emit('edit', signer),
    onSetDefault: (signer) => emit('setDefault', signer),
    onToggleActive: (signer) => emit('toggleActive', signer),
    onDelete: props.deleteSigner,
  }),
)
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar penandatangan</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data penandatangan.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredSigners"
      :is-loading="isLoading"
      hide-pagination
      item-label="penandatangan"
    >
      <template
        v-if="canManage"
        #header-left
      >
        <Button
          type="button"
          data-testid="add-signer-button"
          @click="emit('add')"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </template>

      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-44"
          label="Cari nama atau jabatan"
        />
      </template>

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari nama atau jabatan"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            search
              ? 'Tidak ada penandatangan yang sesuai dengan pencarian.'
              : 'Belum ada penandatangan yang terdaftar.'
          "
        />
      </template>
    </DataTable>
  </div>
</template>
