<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { FileSpreadsheet, Plus, RotateCcw, Upload } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Button } from '@mts241alikhlash/ui/button'
import CsvImportDialog from '../components/CsvImportDialog.vue'
import DeletePackDialog from '../components/DeletePackDialog.vue'
import PackCardItem from '../components/PackCardItem.vue'
import PackMetaDialog from '../components/PackMetaDialog.vue'
import { useQuestionBank } from '../composables/useQuestionBank'
import type { QuestionItem, QuestionPack } from '../domain/types'
import type { PackMetaFormValues } from '../schemas/pack-form-schemas'

const router = useRouter()
const bank = useQuestionBank()
const createOpen = ref(false)
const csvOpen = ref(false)
const deleteDialogOpen = ref(false)
const deletingPack = ref<QuestionPack | null>(null)
const jsonInputRef = ref<HTMLInputElement | null>(null)

async function runBankAction(action: () => Promise<void>): Promise<void> {
  try {
    await action()
  } catch {
    toast.error('Penyimpanan browser gagal diakses. Coba muat ulang halaman.')
  }
}

onMounted(() => {
  void runBankAction(async () => {
    await bank.loadPacks()
  })
})

async function onCreatePack(meta: PackMetaFormValues): Promise<void> {
  await runBankAction(async () => {
    const created = await bank.createPack(meta)
    toast.success(`Paket "${created.title}" berhasil dibuat.`)
    await router.push({
      name: 'question-bank-editor',
      params: { packId: created.id },
    })
  })
}

async function onDuplicate(id: string): Promise<void> {
  await runBankAction(async () => {
    const copy = await bank.duplicatePack(id)
    if (copy) toast.success(`Paket "${copy.title}" berhasil diduplikasi.`)
  })
}

function requestDeletePack(pack: QuestionPack): void {
  deletingPack.value = pack
  deleteDialogOpen.value = true
}

async function confirmDelete(): Promise<void> {
  const target = deletingPack.value
  if (!target) return
  deletingPack.value = null
  deleteDialogOpen.value = false
  await runBankAction(async () => {
    await bank.deletePack(target.id)
    toast.success(`Paket "${target.title}" dihapus.`)
  })
}

async function onJsonSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement | null
  const file = input?.files?.[0]
  if (!file) return
  try {
    const raw = await file.text()
    const result = await bank.importJsonFile(raw)
    if (!result.ok) {
      toast.error(result.error)
      return
    }
    toast.success(`Paket "${result.pack.title}" berhasil diimpor.`)
  } catch {
    toast.error('File JSON gagal diimpor ke penyimpanan browser.')
  } finally {
    if (input) input.value = ''
  }
}

async function onImportCsv(payload: {
  title: string
  subject: string
  questions: QuestionItem[]
}): Promise<void> {
  await runBankAction(async () => {
    const created = await bank.importCsvPack(
      { title: payload.title, subject: payload.subject },
      payload.questions,
    )
    toast.success(
      `Paket "${created.title}" (${created.questions.length} soal) berhasil diimpor.`,
    )
  })
}

async function onRestoreSeeds(): Promise<void> {
  await runBankAction(async () => {
    const added = await bank.restoreSeeds()
    if (added === 0) {
      toast.info('Semua paket contoh sudah ada di Bank Soal.')
      return
    }
    toast.success(`${added} paket contoh berhasil dimuat ulang.`)
  })
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">Bank Soal Bersama</h1>
        <p class="text-sm text-muted-foreground">
          Simpan paket soal per mapel di browser, ekspor/impor JSON untuk
          dibagikan, atau impor massal dari CSV Excel.
        </p>
      </div>

      <div class="flex flex-wrap gap-2">
        <Button
          type="button"
          @click="createOpen = true"
        >
          <Plus class="size-4" />
          Buat Paket
        </Button>
        <Button
          type="button"
          variant="outline"
          @click="csvOpen = true"
        >
          <FileSpreadsheet class="size-4" />
          Impor CSV
        </Button>
        <Button
          type="button"
          variant="outline"
          @click="jsonInputRef?.click()"
        >
          <Upload class="size-4" />
          Impor JSON
        </Button>
        <Button
          type="button"
          variant="ghost"
          @click="onRestoreSeeds"
        >
          <RotateCcw class="size-4" />
          Muat Contoh
        </Button>
        <input
          ref="jsonInputRef"
          type="file"
          accept=".json,application/json"
          class="hidden"
          @change="onJsonSelected"
        />
      </div>
    </section>

    <div
      v-if="!bank.loading.value && bank.packs.value.length === 0"
      data-testid="empty-packs-state"
      class="rounded-lg border border-dashed border-border p-8 text-center"
    >
      <p class="font-medium">Belum ada paket soal tersimpan.</p>
      <p class="mt-1 text-sm text-muted-foreground">
        Buat paket baru, impor dari CSV/JSON, atau muat ulang paket contoh.
      </p>
      <div class="mt-4 flex flex-wrap justify-center gap-2">
        <Button
          type="button"
          @click="createOpen = true"
        >
          <Plus class="size-4" />
          Buat Paket
        </Button>
        <Button
          type="button"
          variant="outline"
          @click="onRestoreSeeds"
        >
          <RotateCcw class="size-4" />
          Muat Contoh
        </Button>
      </div>
    </div>

    <section
      v-else
      class="grid gap-4 md:grid-cols-2 lg:grid-cols-3"
    >
      <PackCardItem
        v-for="pack in bank.packs.value"
        :key="pack.id"
        :pack="pack"
        @export="bank.exportPackJson($event)"
        @duplicate="onDuplicate"
        @delete="requestDeletePack"
      />
    </section>

    <PackMetaDialog
      v-model:open="createOpen"
      mode="create"
      @submit="onCreatePack"
    />

    <CsvImportDialog
      v-model:open="csvOpen"
      @import="onImportCsv"
    />

    <DeletePackDialog
      v-model:open="deleteDialogOpen"
      :pack-title="deletingPack?.title ?? ''"
      @confirm="confirmDelete"
    />
  </div>
</template>
