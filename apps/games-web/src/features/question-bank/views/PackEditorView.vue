<script setup lang="ts">
import { ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowLeft } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Button } from '@mts241alikhlash/ui/button'
import DeleteQuestionDialog from '../components/DeleteQuestionDialog.vue'
import PackEditorHeader from '../components/PackEditorHeader.vue'
import PackMetaDialog from '../components/PackMetaDialog.vue'
import QuestionFormDialog from '../components/QuestionFormDialog.vue'
import QuestionListItem from '../components/QuestionListItem.vue'
import { useQuestionBank } from '../composables/useQuestionBank'
import type { QuestionItem, QuestionPack } from '../domain/types'
import type { PackMetaFormValues } from '../schemas/pack-form-schemas'

const route = useRoute()
const router = useRouter()
const bank = useQuestionBank()

const pack = ref<QuestionPack | null>(null)
const notFound = ref(false)
const metaDialogOpen = ref(false)
const questionDialogOpen = ref(false)
const deleteDialogOpen = ref(false)
const editingQuestion = ref<QuestionItem | null>(null)
const deletingQuestion = ref<QuestionItem | null>(null)

async function loadCurrent(packId: string): Promise<void> {
  notFound.value = false
  pack.value = null
  try {
    const found = await bank.getPack(packId)
    if (!found) {
      notFound.value = true
      return
    }
    pack.value = found
  } catch {
    toast.error('Gagal memuat paket soal dari penyimpanan browser.')
  }
}

watch(
  () => String(route.params.packId ?? ''),
  (packId) => {
    void loadCurrent(packId)
  },
  { immediate: true },
)

async function persistPack(next: QuestionPack): Promise<boolean> {
  try {
    pack.value = await bank.updatePack(next)
    return true
  } catch {
    toast.error('Gagal menyimpan perubahan ke penyimpanan browser.')
    return false
  }
}

async function onUpdateMeta(meta: PackMetaFormValues): Promise<void> {
  if (!pack.value) return
  const ok = await persistPack({
    ...pack.value,
    title: meta.title,
    subject: meta.subject,
    description: meta.description,
  })
  if (ok) toast.success('Informasi paket diperbarui.')
}

function openCreateQuestion(): void {
  editingQuestion.value = null
  questionDialogOpen.value = true
}

function openEditQuestion(item: QuestionItem): void {
  editingQuestion.value = item
  questionDialogOpen.value = true
}

function requestDeleteQuestion(id: string): void {
  deletingQuestion.value =
    pack.value?.questions.find((q) => q.id === id) ?? null
  deleteDialogOpen.value = deletingQuestion.value !== null
}

async function confirmDeleteQuestion(): Promise<void> {
  if (!pack.value || !deletingQuestion.value) return
  const targetId = deletingQuestion.value.id
  deletingQuestion.value = null
  deleteDialogOpen.value = false
  const questions = pack.value.questions.filter((q) => q.id !== targetId)
  const ok = await persistPack({ ...pack.value, questions })
  if (ok) toast.success('Soal dihapus.')
}

async function onSaveQuestion(item: QuestionItem): Promise<void> {
  if (!pack.value) return
  const exists = pack.value.questions.some((q) => q.id === item.id)
  const questions = exists
    ? pack.value.questions.map((q) => (q.id === item.id ? item : q))
    : [...pack.value.questions, item]
  const ok = await persistPack({ ...pack.value, questions })
  if (ok) toast.success(exists ? 'Soal diperbarui.' : 'Soal ditambahkan.')
}

async function onMoveQuestion(payload: {
  index: number
  direction: -1 | 1
}): Promise<void> {
  if (!pack.value) return
  const targetIndex = payload.index + payload.direction
  if (targetIndex < 0 || targetIndex >= pack.value.questions.length) return
  const copy = [...pack.value.questions]
  const current = copy[payload.index]
  const swap = copy[targetIndex]
  if (!current || !swap) return
  copy[payload.index] = swap
  copy[targetIndex] = current
  await persistPack({ ...pack.value, questions: copy })
}
</script>

<template>
  <div class="space-y-6">
    <div class="flex items-center justify-between gap-2">
      <Button
        type="button"
        variant="ghost"
        size="sm"
        @click="router.push({ name: 'question-bank' })"
      >
        <ArrowLeft class="size-4" />
        Kembali ke Bank Soal
      </Button>
    </div>

    <div
      v-if="notFound"
      class="rounded-lg border border-border p-6 text-center"
    >
      <p class="font-medium">Paket soal tidak ditemukan.</p>
    </div>

    <template v-else-if="pack">
      <PackEditorHeader
        :pack="pack"
        @add-question="openCreateQuestion"
        @edit-meta="metaDialogOpen = true"
        @export-json="bank.exportPackJson(pack)"
      />

      <div
        v-if="pack.questions.length === 0"
        class="rounded-lg border border-dashed border-border p-8 text-center text-sm text-muted-foreground"
      >
        Belum ada soal di paket ini. Klik <strong>Tambah Soal</strong> untuk
        mulai mengisi.
      </div>

      <section
        v-else
        class="space-y-3"
      >
        <QuestionListItem
          v-for="(item, idx) in pack.questions"
          :key="item.id"
          :item="item"
          :index="idx"
          :total="pack.questions.length"
          @edit="openEditQuestion"
          @delete="requestDeleteQuestion"
          @move="onMoveQuestion"
        />
      </section>

      <PackMetaDialog
        v-model:open="metaDialogOpen"
        mode="edit"
        :initial="{
          title: pack.title,
          subject: pack.subject,
          description: pack.description,
        }"
        @submit="onUpdateMeta"
      />

      <QuestionFormDialog
        v-model:open="questionDialogOpen"
        :editing="editingQuestion"
        @save="onSaveQuestion"
      />

      <DeleteQuestionDialog
        v-model:open="deleteDialogOpen"
        :prompt-preview="deletingQuestion?.prompt ?? ''"
        @confirm="confirmDeleteQuestion"
      />
    </template>
  </div>
</template>
