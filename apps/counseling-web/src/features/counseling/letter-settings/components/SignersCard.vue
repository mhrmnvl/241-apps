<script setup lang="ts">
import { computed } from 'vue'
import { ActionCell, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { LetterSigner } from '../types'
import { createSignerColumns } from './signersColumns'

const props = defineProps<{
  signers: readonly LetterSigner[]
  isLoading: boolean
  deleteSigner: (id: string) => Promise<boolean>
}>()

const emit = defineEmits<{
  create: []
  edit: [signer: LetterSigner]
  setDefault: [signer: LetterSigner]
}>()

const columns = computed(() =>
  createSignerColumns({
    onEdit: (signer) => emit('edit', signer),
    onSetDefault: (signer) => emit('setDefault', signer),
    onDelete: async (signer) => {
      await props.deleteSigner(signer.id)
      return true
    },
  }),
)

void ActionCell
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Daftar Penandatangan Surat</CardTitle>
      <Button
        type="button"
        size="sm"
        data-testid="add-signer-button"
        @click="emit('create')"
      >
        <Plus aria-hidden="true" />
        Tambah Penandatangan
      </Button>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="[...signers]"
        :is-loading="isLoading"
        hide-pagination
        hide-per-page
        item-label="penandatangan"
      >
        <template #empty>
          <DataTableEmpty message="Belum ada penandatangan surat terdaftar." />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
