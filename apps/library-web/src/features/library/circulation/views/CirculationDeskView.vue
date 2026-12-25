<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import BorrowDeskPanel from '../components/BorrowDeskPanel.vue'
import ReturnDeskPanel from '../components/ReturnDeskPanel.vue'
import { useCirculationDesk } from '../composables/useCirculationDesk'
import type {
  BorrowCopyInput,
  LoanSettlement,
  ReturnByCodeInput,
} from '../types'

const {
  borrowerType,
  borrowerSearch,
  borrowers,
  borrowersPending,
  borrowMutation,
  returnByCodeMutation,
  lookupCopy,
} = useCirculationDesk()

const borrowPanelRef = ref<InstanceType<typeof BorrowDeskPanel> | null>(null)
const returnPanelRef = ref<InstanceType<typeof ReturnDeskPanel> | null>(null)
const borrowError = ref<string | null>(null)
const returnError = ref<string | null>(null)
const lastSettlement = ref<LoanSettlement | null>(null)

async function handleBorrow(payload: BorrowCopyInput) {
  borrowError.value = null
  try {
    await borrowMutation.mutateAsync(payload)
    borrowPanelRef.value?.clearAfterSuccess()
  } catch (error: unknown) {
    borrowError.value = readServiceError(error, 'Gagal mencatat peminjaman.')
  }
}

async function handleReturnByCode(payload: ReturnByCodeInput) {
  returnError.value = null
  try {
    lastSettlement.value = await returnByCodeMutation.mutateAsync(payload)
    returnPanelRef.value?.clearAfterSuccess()
  } catch (error: unknown) {
    returnError.value = readServiceError(error, 'Gagal mencatat pengembalian.')
  }
}
</script>

<template>
  <PageCard title="Meja Sirkulasi">
    <Tabs default-value="borrow">
      <TabsList>
        <TabsTrigger value="borrow">Peminjaman Cepat</TabsTrigger>
        <TabsTrigger value="return">Pengembalian Cepat</TabsTrigger>
      </TabsList>

      <TabsContent
        value="borrow"
        class="mt-4"
      >
        <BorrowDeskPanel
          ref="borrowPanelRef"
          v-model:borrower-type="borrowerType"
          v-model:borrower-search="borrowerSearch"
          :borrowers="borrowers"
          :borrowers-pending="borrowersPending"
          :submitting="borrowMutation.isPending.value"
          :error-message="borrowError"
          :lookup-copy="lookupCopy"
          @submit="handleBorrow"
        />
      </TabsContent>

      <TabsContent
        value="return"
        class="mt-4"
      >
        <ReturnDeskPanel
          ref="returnPanelRef"
          :submitting="returnByCodeMutation.isPending.value"
          :error-message="returnError"
          :last-settlement="lastSettlement"
          @submit="handleReturnByCode"
        />
      </TabsContent>
    </Tabs>
  </PageCard>
</template>
