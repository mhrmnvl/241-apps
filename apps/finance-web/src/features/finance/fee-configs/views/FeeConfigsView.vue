<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import ConcessionFormDialog from '../components/ConcessionFormDialog.vue'
import ConcessionsTab from '../components/ConcessionsTab.vue'
import FeePackageFormDialog from '../components/FeePackageFormDialog.vue'
import FeePackagesTab from '../components/FeePackagesTab.vue'
import FeeTypeFormDialog from '../components/FeeTypeFormDialog.vue'
import FeeTypesTab from '../components/FeeTypesTab.vue'
import { useFeeConfigs } from '../composables/useFeeConfigs'
import { useFeeConfigsDialogs } from '../composables/useFeeConfigsDialogs'

const {
  canManage,
  feeTypes,
  feeTypesPending,
  feeTypesError,
  refetchFeeTypes,
  feePackages,
  feePackagesPending,
  feePackagesError,
  refetchFeePackages,
  concessions,
  concessionsPending,
  concessionsError,
  refetchConcessions,
  funds,
  accounts,
  students,
  applicants,
  payersByUserId,
  createFeeTypeMutation,
  updateFeeTypeMutation,
  createFeePackageMutation,
  updateFeePackageMutation,
  createConcessionMutation,
  updateConcessionMutation,
} = useFeeConfigs()

const activeTab = ref('types')

const dialogs = useFeeConfigsDialogs({
  createFeeType: (payload) => createFeeTypeMutation.mutateAsync(payload),
  updateFeeType: (args) => updateFeeTypeMutation.mutateAsync(args),
  toggleFeeType: (args) => updateFeeTypeMutation.mutate(args),
  createFeePackage: (payload) => createFeePackageMutation.mutateAsync(payload),
  updateFeePackage: (args) => updateFeePackageMutation.mutateAsync(args),
  toggleFeePackage: (args) => updateFeePackageMutation.mutate(args),
  createConcession: (payload) => createConcessionMutation.mutateAsync(payload),
  updateConcession: (args) => updateConcessionMutation.mutateAsync(args),
  toggleConcession: (args) => updateConcessionMutation.mutate(args),
})

const showAddButton = computed(() => {
  if (!canManage.value) return false
  if (activeTab.value === 'types') return !feeTypesError.value
  if (activeTab.value === 'packages') return !feePackagesError.value
  return !concessionsError.value
})

const addButtonTestId = computed(() => {
  if (activeTab.value === 'types') return 'add-fee-type-button'
  if (activeTab.value === 'packages') return 'add-fee-package-button'
  return 'add-concession-button'
})

function handleAddActiveTab() {
  if (activeTab.value === 'types') {
    dialogs.openCreateFeeType()
    return
  }
  if (activeTab.value === 'packages') {
    dialogs.openCreateFeePackage()
    return
  }
  dialogs.openCreateConcession()
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Paket &amp; Tarif</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto p-4"
      >
        <Tabs
          v-model="activeTab"
          class="shrink-0"
        >
          <Card
            gap="none"
            class="overflow-hidden"
          >
            <div
              class="flex flex-row items-stretch justify-between gap-3 border-b bg-muted/30 px-4"
            >
              <TabsList class="-mb-px items-stretch border-b-0">
                <TabsTrigger value="types">Jenis Biaya</TabsTrigger>
                <TabsTrigger value="packages">Paket Biaya PPDB</TabsTrigger>
                <TabsTrigger value="concessions">Keringanan Santri</TabsTrigger>
              </TabsList>
              <Button
                v-if="showAddButton"
                type="button"
                class="my-1.5 shrink-0 self-center"
                :data-testid="addButtonTestId"
                @click="handleAddActiveTab"
              >
                <Plus aria-hidden="true" />
                Tambah
              </Button>
            </div>

            <CardContent class="p-4">
              <TabsContent value="types">
                <FeeTypesTab
                  :fee-types="feeTypes"
                  :funds="funds"
                  :accounts="accounts"
                  :is-loading="feeTypesPending"
                  :is-error="feeTypesError"
                  :can-manage="canManage"
                  @edit="dialogs.openEditFeeType"
                  @toggle-status="dialogs.toggleFeeTypeStatus"
                  @retry="() => void refetchFeeTypes()"
                />
              </TabsContent>

              <TabsContent value="packages">
                <FeePackagesTab
                  :fee-packages="feePackages"
                  :is-loading="feePackagesPending"
                  :is-error="feePackagesError"
                  :can-manage="canManage"
                  @edit="dialogs.openEditFeePackage"
                  @toggle-status="dialogs.toggleFeePackageStatus"
                  @retry="() => void refetchFeePackages()"
                />
              </TabsContent>

              <TabsContent value="concessions">
                <ConcessionsTab
                  :concessions="concessions"
                  :fee-types="feeTypes"
                  :payers-by-user-id="payersByUserId"
                  :is-loading="concessionsPending"
                  :is-error="concessionsError"
                  :can-manage="canManage"
                  @edit="dialogs.openEditConcession"
                  @toggle-status="dialogs.toggleConcessionStatus"
                  @retry="() => void refetchConcessions()"
                />
              </TabsContent>
            </CardContent>
          </Card>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <FeeTypeFormDialog
      v-model:open="dialogs.feeTypeDialogOpen.value"
      :funds="funds"
      :accounts="accounts"
      :editing="dialogs.editingFeeType.value"
      :submitting="
        createFeeTypeMutation.isPending.value ||
        updateFeeTypeMutation.isPending.value
      "
      :error-message="dialogs.feeTypeFormError.value"
      @create="dialogs.handleCreateFeeType"
      @update="dialogs.handleUpdateFeeType"
    />

    <FeePackageFormDialog
      v-model:open="dialogs.feePackageDialogOpen.value"
      :fee-types="feeTypes"
      :editing="dialogs.editingFeePackage.value"
      :submitting="
        createFeePackageMutation.isPending.value ||
        updateFeePackageMutation.isPending.value
      "
      :error-message="dialogs.feePackageFormError.value"
      @create="dialogs.handleCreateFeePackage"
      @update="dialogs.handleUpdateFeePackage"
    />

    <ConcessionFormDialog
      v-model:open="dialogs.concessionDialogOpen.value"
      :fee-types="feeTypes"
      :students="students"
      :applicants="applicants"
      :payers-by-user-id="payersByUserId"
      :editing="dialogs.editingConcession.value"
      :submitting="
        createConcessionMutation.isPending.value ||
        updateConcessionMutation.isPending.value
      "
      :error-message="dialogs.concessionFormError.value"
      @create="dialogs.handleCreateConcession"
      @update="dialogs.handleUpdateConcession"
    />
  </div>
</template>
