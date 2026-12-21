<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Download, FileSpreadsheet, FileUp } from '@lucide/vue'
import { BackButton, FileDropzone } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Spinner } from '@mts241alikhlash/ui/spinner'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { examBankService } from '@/features/exam-bank/services/examBankService'
import ApprovedEditNotice from '../components/ApprovedEditNotice.vue'
import ImportPreviewDialog from '../components/ImportPreviewDialog.vue'
import ImportResultAlert from '../components/ImportResultAlert.vue'
import VerticalTemplateDialog from '../components/VerticalTemplateDialog.vue'
import { usePackageBuilder } from '../composables/usePackageBuilder'
import { usePackageImport } from '../composables/usePackageImport'

const route = useRoute()
const router = useRouter()

const packageId = computed(() => String(route.params.id ?? ''))
const builder = usePackageBuilder(packageId)
const { pkg, canEdit } = builder
const loading = ref(true)
const templateOpen = ref(false)

const {
  file,
  preview,
  confirmDuplicates,
  previewOpen,
  previewing,
  importing,
  problem,
  fileProblem,
  result,
  canSubmit,
  pickFile,
  clearFile,
  submit,
} = usePackageImport(packageId)

useBreadcrumbs(() => [
  { title: 'Paket Soal', href: '/exam/packages' },
  {
    title: pkg.value?.title ?? 'Paket',
    href: `/exam/packages/${packageId.value}`,
  },
  { title: 'Impor Soal' },
])

async function init() {
  loading.value = true
  result.value = null
  await builder.load()
  if (builder.notFound.value) {
    await router.replace('/exam/packages')
    return
  }
  await examBankService.loadReferences()
  loading.value = false
}

watch(packageId, init)
onMounted(init)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke paket"
            @click="router.push(`/exam/packages/${packageId}`)"
          />
          <CardTitle size="lg">Impor Soal</CardTitle>
        </div>
      </CardHeader>
      <CardContent
        v-if="!loading"
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="!canEdit"
          class="rounded-md border bg-muted/30 px-4 py-2 text-control"
          role="status"
        >
          Paket ini tidak bisa diubah, jadi soal tidak bisa diimpor ke dalamnya.
        </div>
        <template v-else>
          <ApprovedEditNotice v-if="pkg?.status === 'APPROVED'" />

          <div class="space-y-3">
            <p class="text-control text-muted-foreground">
              Soal masuk ke paket {{ pkg?.title }}. Unduh template, isi soalnya,
              lalu unggah. Pratinjau terbuka sebelum soal disimpan.
            </p>
            <div class="flex flex-wrap gap-2">
              <Button
                type="button"
                variant="outline"
                @click="examBankService.downloadTemplate('xlsx')"
              >
                <FileSpreadsheet class="size-4" />
                Template Excel
              </Button>
              <Button
                type="button"
                variant="outline"
                @click="examBankService.downloadTemplate('docx')"
              >
                <FileUp class="size-4" />
                Template Word
              </Button>
              <Button
                type="button"
                variant="outline"
                @click="templateOpen = true"
              >
                <Download class="size-4" />
                Template Word (vertikal)
              </Button>
            </div>
            <VerticalTemplateDialog v-model:open="templateOpen" />
          </div>

          <FileDropzone
            accept=".xlsx,.docx"
            :file-name="file?.name"
            clearable
            :invalid="fileProblem"
            aria-label="Pilih berkas soal"
            hint="Excel (.xlsx) atau Word (.docx), maks. 10 MB"
            @change="pickFile"
            @clear="clearFile"
          />

          <div
            v-if="previewing"
            class="flex items-center gap-2 text-control text-muted-foreground"
            role="status"
          >
            <Spinner />
            Membaca berkas…
          </div>

          <Alert
            v-if="problem"
            variant="destructive"
          >
            <AlertDescription>{{ problem }}</AlertDescription>
          </Alert>

          <div
            v-if="file && !previewing"
            class="flex flex-wrap gap-2"
          >
            <Button
              v-if="preview"
              type="button"
              variant="outline"
              @click="previewOpen = true"
            >
              Lihat pratinjau
            </Button>
          </div>

          <ImportResultAlert
            v-if="result"
            :result="result"
            @back="router.push(`/exam/packages/${packageId}`)"
          />

          <ImportPreviewDialog
            v-model:open="previewOpen"
            v-model:confirm-duplicates="confirmDuplicates"
            :preview="preview"
            :importing="importing"
            :can-submit="canSubmit"
            @submit="submit"
          />
        </template>
      </CardContent>
    </Card>
  </div>
</template>
