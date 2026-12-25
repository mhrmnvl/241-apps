<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import MyFinesTab from '../components/MyFinesTab.vue'
import MyLoansTab from '../components/MyLoansTab.vue'
import { useMyLibrary } from '../composables/useMyLibrary'

const activeTab = useQueryState(
  'tab',
  queryEnum(['loans', 'fines'] as const, 'loans'),
)

const {
  loanPage,
  loanPageSize,
  loanStatus,
  loans,
  totalLoans,
  loansPending,
  loansError,
  refetchLoans,
  finePage,
  finePageSize,
  fineStatus,
  fines,
  totalFines,
  finesPending,
  finesError,
  refetchFines,
} = useMyLibrary()
</script>

<template>
  <PageCard title="Pinjaman Saya">
    <Tabs v-model="activeTab">
      <TabsList>
        <TabsTrigger value="loans">Pinjaman Saya</TabsTrigger>
        <TabsTrigger value="fines">Denda Saya</TabsTrigger>
      </TabsList>

      <TabsContent
        value="loans"
        class="mt-4"
      >
        <MyLoansTab
          v-model:page="loanPage"
          v-model:page-size="loanPageSize"
          v-model:status="loanStatus"
          :loans="loans"
          :total-loans="totalLoans"
          :is-pending="loansPending"
          :is-error="loansError"
          @retry="() => void refetchLoans()"
        />
      </TabsContent>

      <TabsContent
        value="fines"
        class="mt-4"
      >
        <MyFinesTab
          v-model:page="finePage"
          v-model:page-size="finePageSize"
          v-model:status="fineStatus"
          :fines="fines"
          :total-fines="totalFines"
          :is-pending="finesPending"
          :is-error="finesError"
          @retry="() => void refetchFines()"
        />
      </TabsContent>
    </Tabs>
  </PageCard>
</template>
