<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQueryClient } from '@tanstack/vue-query'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import PackageReviewFooter from '../components/PackageReviewFooter.vue'
import PackageReviewQuestionCard from '../components/PackageReviewQuestionCard.vue'
import PackageReviewSidebar from '../components/PackageReviewSidebar.vue'
import ReturnPackageDialog from '../components/ReturnPackageDialog.vue'
import { usePackageReview } from '../composables/usePackageReview'
import { examPackageService } from '../services/examPackageService'

const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()
const { user } = useAuthSession()

const packageId = computed(() => String(route.params.id ?? ''))
const review = usePackageReview(packageId)
const { pkg, questions, notes, canReview, canDecide, busy, error } = review

const activeIndex = ref(0)
const returnOpen = ref(false)

const items = computed(() => pkg.value?.items ?? [])
const activeItem = computed(() => items.value[activeIndex.value] ?? null)
const activeQuestion = computed(() =>
  activeItem.value ? questions.value[activeItem.value.questionId] : undefined,
)
const noteCount = computed(
  () => Object.values(notes.value).filter((text) => text.trim() !== '').length,
)
const wroteIt = computed(
  () => pkg.value !== null && pkg.value.createdById === user.value?.id,
)

useBreadcrumbs(() => [
  { title: 'Persetujuan Paket', href: '/exam/package-approvals' },
  { title: pkg.value?.title ?? 'Paket' },
])

function selectItem(index: number) {
  activeIndex.value = index
}

function refreshLists() {
  return queryClient.invalidateQueries({
    queryKey: ['exam-package', 'packages'],
  })
}

async function approve() {
  if (await review.approve()) {
    await refreshLists()
    await router.push('/exam/package-approvals')
  }
}

async function giveBack(note: string) {
  if (await review.returnPackage(note)) {
    returnOpen.value = false
    await refreshLists()
    await router.push('/exam/package-approvals')
  }
}

async function init() {
  await review.load()
  if (review.notFound.value) await router.replace('/exam/package-approvals')
}

watch(packageId, init)
onMounted(() => {
  void examPackageService.loadReferences()
  return init()
})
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
            label="Kembali ke Persetujuan Paket"
            @click="router.push('/exam/package-approvals')"
          />
          <CardTitle
            size="lg"
            class="truncate"
            >{{ pkg?.title ?? 'Tinjau Paket' }}</CardTitle
          >
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-2 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="review.loadFailed.value"
          class="flex flex-wrap items-center gap-3 rounded-md border p-4 text-control"
          role="alert"
        >
          Paket tidak dapat dimuat.
          <Button
            variant="outline"
            @click="review.load()"
          >
            Coba lagi
          </Button>
        </div>

        <template v-else-if="pkg">
          <div
            v-if="!canReview"
            class="rounded-md border bg-muted/30 p-3 text-control"
            role="status"
          >
            Paket ini tidak sedang menunggu tinjauan.
          </div>
          <div
            v-if="wroteIt && canReview"
            class="rounded-md border bg-muted/30 p-3 text-control"
            role="status"
          >
            Anda menyusun paket ini, jadi penyetujuan harus dilakukan orang
            lain. Anda tetap bisa mengembalikannya.
          </div>
          <div
            v-if="error"
            class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control"
            role="alert"
          >
            {{ error }}
          </div>
          <div
            v-if="review.unreadable.value.size > 0"
            class="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-control"
            role="alert"
          >
            {{ review.unreadable.value.size }} soal tidak bisa dimuat. Muat
            ulang halaman sebelum menyetujui atau mengembalikan paket.
          </div>

          <div class="grid gap-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
            <PackageReviewSidebar
              :items="items"
              :active-index="activeIndex"
              @select="selectItem"
            />
            <div class="flex min-w-0 flex-col gap-2">
              <div class="flex flex-wrap items-center gap-2 lg:hidden">
                <Select
                  :model-value="String(activeIndex)"
                  @update:model-value="(value) => selectItem(Number(value))"
                >
                  <SelectTrigger
                    class="w-40"
                    aria-label="Pilih soal"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem
                      v-for="(item, index) in items"
                      :key="item.questionId"
                      :value="String(index)"
                    >
                      Soal {{ item.position }}
                    </SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <PackageReviewQuestionCard
                v-if="activeItem"
                :item="activeItem"
                :question="activeQuestion"
                :can-review="canReview"
                :note="notes[activeItem.questionId] ?? ''"
                @update:note="review.setNote(activeItem.questionId, $event)"
              />
            </div>
          </div>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <PackageReviewFooter
      v-if="pkg && canReview"
      :wrote-it="wroteIt"
      :busy="busy"
      :can-decide="canDecide"
      @back="router.push('/exam/package-approvals')"
      @return-package="returnOpen = true"
      @approve="approve"
    />

    <ReturnPackageDialog
      v-model:open="returnOpen"
      :note-count="noteCount"
      :busy="busy"
      :error="review.returnError.value"
      @confirm="giveBack"
    />
  </div>
</template>
