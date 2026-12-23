<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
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
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import CounselingLetterPrintDocument from '../components/CounselingLetterPrintDocument.vue'
import LetterDetailActions from '../components/LetterDetailActions.vue'
import LetterDetailDialogs from '../components/LetterDetailDialogs.vue'
import LetterEvidencePanel from '../components/LetterEvidencePanel.vue'
import LetterSummaryBox from '../components/LetterSummaryBox.vue'
import { useLetterDetail } from '../composables/useLetterDetail'

const route = useRoute()
const router = useRouter()
const { hasPermission } = useAuthSession()

const canUpdate = computed(() => hasPermission('counseling-letters.update'))
const canIssue = computed(() => hasPermission('counseling-letters.issue'))
const canVoid = computed(() => hasPermission('counseling-letters.void'))
const canDelete = computed(() => hasPermission('counseling-letters.delete'))

const letterId = computed(() => String(route.params.id ?? ''))
const {
  letter,
  isPending,
  isError,
  refetch,
  issueMutation,
  voidMutation,
  deleteMutation,
  uploadArchiveMutation,
  linkEvidenceMutation,
  uploadAttachmentMutation,
  updateAttachmentMutation,
  deleteAttachmentMutation,
} = useLetterDetail(letterId)

useBreadcrumbs(() => [
  { title: 'Surat Internal', href: '/letters' },
  {
    title:
      letter.value?.letterNumber ?? letter.value?.subject ?? 'Detail Surat',
  },
])

const activeTab = ref('summary')
const uploadScanOpen = ref(false)
const voidOpen = ref(false)
const voidError = ref<string | null>(null)

async function handleDelete() {
  try {
    await deleteMutation.mutateAsync()
    await router.push('/letters')
  } catch {
    return
  }
}

async function handleVoid(voidReason: string) {
  voidError.value = null
  try {
    await voidMutation.mutateAsync({ voidReason })
    voidOpen.value = false
  } catch (err: unknown) {
    voidError.value = readServiceError(err, 'Gagal membatalkan surat.')
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      data-print-shell
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader
        standard
        class="print:hidden"
      >
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Surat Internal"
            @click="() => void router.push('/letters')"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ letter?.letterNumber ?? letter?.subject ?? 'Detail Surat' }}
          </CardTitle>
        </div>
        <LetterDetailActions
          v-if="letter"
          :letter="letter"
          :can-update="canUpdate"
          :can-issue="canIssue"
          :can-void="canVoid"
          :can-delete="canDelete"
          :issuing="issueMutation.isPending.value"
          :deleting="deleteMutation.isPending.value"
          @issue="issueMutation.mutate()"
          @delete="handleDelete"
          @open-upload-scan="uploadScanOpen = true"
          @open-void="
            () => {
              voidError = null
              voidOpen = true
            }
          "
        />
      </CardHeader>

      <CardContent
        data-print-shell
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat detail surat</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Surat tidak ditemukan atau gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <div
          v-else-if="isPending"
          class="space-y-4"
        >
          <Skeleton class="h-32 w-full rounded-lg" />
          <Skeleton class="h-64 w-full rounded-lg" />
        </div>

        <template v-else-if="letter">
          <Tabs v-model="activeTab">
            <TabsList class="print:hidden">
              <TabsTrigger value="summary"
                >Ringkasan &amp; Lampiran</TabsTrigger
              >
              <TabsTrigger value="preview">Pratinjau Cetak</TabsTrigger>
            </TabsList>

            <TabsContent
              value="summary"
              class="mt-4 space-y-4"
            >
              <LetterSummaryBox :letter="letter" />

              <LetterEvidencePanel
                :letter="letter"
                :can-update="canUpdate"
                :uploading="uploadAttachmentMutation.isPending.value"
                :linking="linkEvidenceMutation.isPending.value"
                :busy="
                  updateAttachmentMutation.isPending.value ||
                  deleteAttachmentMutation.isPending.value
                "
                :upload-attachment="
                  (input) => uploadAttachmentMutation.mutateAsync(input)
                "
                :link-evidence="
                  (input) => linkEvidenceMutation.mutateAsync(input)
                "
                @toggle-print="
                  updateAttachmentMutation.mutate({
                    entryId: $event.entryId,
                    data: { includeInPrint: $event.includeInPrint },
                  })
                "
                @delete-attachment="deleteAttachmentMutation.mutate($event)"
              />
            </TabsContent>

            <TabsContent
              value="preview"
              class="mt-4 print:mt-0"
            >
              <CounselingLetterPrintDocument
                v-if="activeTab === 'preview'"
                :letter="letter"
              />
            </TabsContent>
          </Tabs>
        </template>
      </CardContent>
      <CardFooter
        plain
        class="print:hidden"
      />
    </Card>

    <LetterDetailDialogs
      v-model:upload-scan-open="uploadScanOpen"
      v-model:void-open="voidOpen"
      :letter="letter"
      :uploading-archive="uploadArchiveMutation.isPending.value"
      :voiding="voidMutation.isPending.value"
      :void-error="voidError"
      :upload-signed-archive="(file) => uploadArchiveMutation.mutateAsync(file)"
      @void="handleVoid"
    />
  </div>
</template>
