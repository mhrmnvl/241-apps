<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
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
import CountersFloorCard from '../components/CountersFloorCard.vue'
import LetterheadFormCard from '../components/LetterheadFormCard.vue'
import LetterSettingsTabError from '../components/LetterSettingsTabError.vue'
import SignerFormDialog from '../components/SignerFormDialog.vue'
import SignersCard from '../components/SignersCard.vue'
import { useLetterSettings } from '../composables/useLetterSettings'
import type {
  CreateSignerInput,
  LetterSigner,
  UpdateSignerInput,
} from '../types'

const activeTab = useQueryState(
  'tab',
  queryEnum(['letterhead', 'signers', 'counters'] as const, 'letterhead'),
)

const {
  counterYear,
  settings,
  settingsPending,
  settingsError,
  refetchSettings,
  signers,
  signersPending,
  signersError,
  refetchSigners,
  counters,
  countersPending,
  countersError,
  refetchCounters,
  employees,
  updateSettingsMutation,
  uploadAssetMutation,
  updateCounterMutation,
  createSignerMutation,
  updateSignerMutation,
  deleteSignerMutation,
  uploadSignatureMutation,
} = useLetterSettings()

const signerDialogOpen = ref(false)
const editingSignerId = ref<string | null>(null)
const signerFormError = ref<string | null>(null)
const editingSigner = computed(() =>
  editingSignerId.value
    ? (signers.value.find((s) => s.id === editingSignerId.value) ?? null)
    : null,
)

function openCreateSigner() {
  editingSignerId.value = null
  signerFormError.value = null
  signerDialogOpen.value = true
}

function openEditSigner(signer: LetterSigner) {
  editingSignerId.value = signer.id
  signerFormError.value = null
  signerDialogOpen.value = true
}

async function handleCreateSigner(payload: CreateSignerInput) {
  signerFormError.value = null
  try {
    await createSignerMutation.mutateAsync(payload)
    signerDialogOpen.value = false
  } catch (err: unknown) {
    signerFormError.value = readServiceError(
      err,
      'Gagal menambahkan penandatangan.',
    )
  }
}

async function handleUpdateSigner(payload: {
  id: string
  data: UpdateSignerInput
}) {
  signerFormError.value = null
  try {
    await updateSignerMutation.mutateAsync(payload)
    signerDialogOpen.value = false
  } catch (err: unknown) {
    signerFormError.value = readServiceError(
      err,
      'Gagal memperbarui penandatangan.',
    )
  }
}

function handleSetDefaultSigner(signer: LetterSigner) {
  updateSignerMutation.mutate({ id: signer.id, data: { isDefault: true } })
}

function onTabChange(val: string | number) {
  if (val === 'letterhead' || val === 'signers' || val === 'counters') {
    activeTab.value = val
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Pengaturan Surat Internal</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Tabs
          :model-value="activeTab"
          @update:model-value="onTabChange"
        >
          <TabsList>
            <TabsTrigger value="letterhead">Kop &amp; Format Nomor</TabsTrigger>
            <TabsTrigger value="signers">Penandatangan</TabsTrigger>
            <TabsTrigger value="counters">Urutan Nomor</TabsTrigger>
          </TabsList>

          <TabsContent
            value="letterhead"
            class="mt-4"
          >
            <LetterSettingsTabError
              v-if="settingsError"
              title="Gagal memuat pengaturan kop surat"
              description="Konfigurasi surat tidak dapat diambil."
              @retry="() => void refetchSettings()"
            />
            <Skeleton
              v-else-if="settingsPending"
              class="h-72 w-full rounded-lg"
            />
            <LetterheadFormCard
              v-else-if="settings"
              :settings="settings"
              :saving="updateSettingsMutation.isPending.value"
              :uploading-asset="uploadAssetMutation.isPending.value"
              :upload-asset="
                (payload) => uploadAssetMutation.mutateAsync(payload)
              "
              @save="updateSettingsMutation.mutate($event)"
            />
          </TabsContent>

          <TabsContent
            value="signers"
            class="mt-4"
          >
            <LetterSettingsTabError
              v-if="signersError"
              title="Gagal memuat daftar penandatangan"
              description="Data penandatangan tidak dapat diambil."
              @retry="() => void refetchSigners()"
            />
            <SignersCard
              v-else
              :signers="signers"
              :is-loading="signersPending"
              :delete-signer="(id) => deleteSignerMutation.mutateAsync(id)"
              @create="openCreateSigner"
              @edit="openEditSigner"
              @set-default="handleSetDefaultSigner"
            />
          </TabsContent>

          <TabsContent
            value="counters"
            class="mt-4"
          >
            <LetterSettingsTabError
              v-if="countersError"
              title="Gagal memuat urutan nomor surat"
              description="Counter penomoran tidak dapat diambil."
              @retry="() => void refetchCounters()"
            />
            <CountersFloorCard
              v-else
              v-model:year="counterYear"
              :counters="counters"
              :is-loading="countersPending"
              :saving="updateCounterMutation.isPending.value"
              @save-counter="updateCounterMutation.mutate($event)"
            />
          </TabsContent>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <SignerFormDialog
      v-model:open="signerDialogOpen"
      :editing="editingSigner"
      :employees="employees"
      :submitting="
        createSignerMutation.isPending.value ||
        updateSignerMutation.isPending.value
      "
      :uploading-signature="uploadSignatureMutation.isPending.value"
      :error-message="signerFormError"
      :upload-signature="
        (payload) => uploadSignatureMutation.mutateAsync(payload)
      "
      @create="handleCreateSigner"
      @update="handleUpdateSigner"
    />
  </div>
</template>
