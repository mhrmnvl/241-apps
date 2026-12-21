<script setup lang="ts">
import { computed, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { AlertCircle, Info, Plus } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import ApprovedEditNotice from '../components/ApprovedEditNotice.vue'
import DraftCardList from '../components/DraftCardList.vue'
import QuestionFormConfirmDialog from '../components/QuestionFormConfirmDialog.vue'
import QuestionFormCreateCard from '../components/QuestionFormCreateCard.vue'
import QuestionFormEditSection from '../components/QuestionFormEditSection.vue'
import QuestionFormFooterAndSheet from '../components/QuestionFormFooterAndSheet.vue'
import { usePackageBuilder } from '../composables/usePackageBuilder'
import { usePackageQuestionForm } from '../composables/usePackageQuestionForm'

const route = useRoute()
const router = useRouter()
const store = useExamBankStore()
const { user } = useAuthSession()

const ownName = computed(
  () =>
    user.value?.profile?.name?.trim() ||
    user.value?.name?.trim() ||
    'Saya sendiri',
)
const packageId = computed(() => String(route.params.id ?? ''))
const questionId = computed(() =>
  typeof route.params.questionId === 'string' ? route.params.questionId : null,
)
const builder = usePackageBuilder(packageId)
const { pkg, canEdit } = builder
const form = usePackageQuestionForm(packageId, questionId, builder)

const note = computed(() =>
  questionId.value === null ? undefined : builder.noteOf(questionId.value),
)

const pageTitle = computed(() =>
  form.isEdit.value
    ? canEdit.value
      ? 'Ubah Soal'
      : 'Detail Soal'
    : 'Tambah Soal',
)

useBreadcrumbs(() => [
  { title: 'Bank Soal', href: '#' },
  { title: 'Paket Soal', href: '/exam/packages' },
  {
    title: pkg.value?.title ?? 'Paket',
    href: `/exam/packages/${packageId.value}`,
  },
  { title: pageTitle.value },
])

watch([packageId, questionId], form.init)
onMounted(form.init)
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
            v-if="form.isEdit.value"
            label="Kembali ke paket"
            @click="router.push(`/exam/packages/${packageId}`)"
          />
          <CardTitle size="lg">
            {{ pageTitle }}
          </CardTitle>
        </div>
        <Button
          v-if="!form.loading.value && canEdit && !form.isEdit.value"
          class="lg:hidden"
          :disabled="form.saving.value"
          @click="form.addCard"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        v-if="!form.loading.value"
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <ApprovedEditNotice v-if="pkg?.status === 'APPROVED' && canEdit" />

        <QuestionFormEditSection
          v-if="form.isEdit.value"
          v-model:draft="form.draft.value"
          :detail="form.detail.value"
          :note="note"
          :can-edit="canEdit"
          :type="form.type.value"
          @update-points="form.setEditPoints"
        />

        <template v-else>
          <Alert v-if="!canEdit">
            <Info class="size-4" />
            <AlertDescription>
              Paket ini tidak bisa diubah, jadi soal baru tidak bisa
              ditambahkan.
            </AlertDescription>
          </Alert>

          <div
            v-else
            class="grid gap-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
          >
            <Card
              gap="none"
              class="hidden min-w-0 lg:flex"
            >
              <CardHeader standard>
                <CardTitle size="md">Daftar soal</CardTitle>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label="Tambah soal"
                  title="Tambah soal"
                  :disabled="form.saving.value"
                  @click="form.addCard"
                >
                  <Plus />
                </Button>
              </CardHeader>
              <CardContent
                variant="flush"
                class="max-h-[60vh] overflow-y-auto"
              >
                <DraftCardList
                  :cards="form.cards.value"
                  :active-index="form.activeIndex.value"
                  :snippet-of="form.snippetOf"
                  @select="form.selectCard"
                  @remove="form.removeCard"
                />
              </CardContent>
            </Card>

            <div
              v-for="card in form.activeCard.value
                ? [form.activeCard.value]
                : []"
              :key="card.key"
              class="flex min-w-0 flex-col gap-2"
            >
              <QuestionFormCreateCard
                :card="card"
                :active-index="form.activeIndex.value"
                @update-draft="(next) => form.setDraft(card, next)"
                @change-type="(value) => form.changeType(card, value)"
                @update-points="(value) => form.setCardPoints(card, value)"
              />
            </div>
          </div>
        </template>

        <Alert
          v-if="form.formError.value"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>{{ form.formError.value }}</AlertDescription>
        </Alert>
      </CardContent>

      <CardFooter
        v-if="!form.loading.value && canEdit && form.isEdit.value"
        standard
        class="justify-end"
      >
        <Button
          type="button"
          :disabled="form.saving.value"
          @click="form.save"
        >
          {{ form.saving.value ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>

    <QuestionFormFooterAndSheet
      v-model:sheet-open="form.sheetOpen.value"
      :show-bar="!form.loading.value && canEdit && !form.isEdit.value"
      :has-active-card="form.activeCard.value !== null"
      :cards="form.cards.value"
      :valid-count="form.validCards.value.length"
      :active-index="form.activeIndex.value"
      :saving="form.saving.value"
      :snippet-of="form.snippetOf"
      @back="router.push(`/exam/packages/${packageId}`)"
      @save="form.save"
      @select="form.selectCard"
      @remove="form.removeCard"
    />

    <QuestionFormConfirmDialog
      v-model:open="form.confirmOpen.value"
      v-model:batch-author-id="form.batchAuthorId.value"
      :package-title="pkg?.title ?? 'Paket ini'"
      :valid-count="form.validCards.value.length"
      :total-points="form.validTotalPoints.value"
      :manage-all="store.manageAll"
      :own-name="ownName"
      :teachers="form.teachers.value"
      :form-error="form.formError.value"
      :saving="form.saving.value"
      @confirm="form.confirmSave"
    />
  </div>
</template>
