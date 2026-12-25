<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useQueryClient } from '@tanstack/vue-query'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import PackageDetailSummary from '../components/PackageDetailSummary.vue'
import PackageReviewAlerts from '../components/PackageReviewAlerts.vue'
import PackageReviewFooter from '../components/PackageReviewFooter.vue'
import PackageReviewQuestionCard from '../components/PackageReviewQuestionCard.vue'
import PackageReviewSidebar from '../components/PackageReviewSidebar.vue'
import ReturnPackageDialog from '../components/ReturnPackageDialog.vue'
import { usePackageReview } from '../composables/usePackageReview'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'
import { queryKeys } from '@/shared/queryKeys'

const route = useRoute()
const router = useRouter()
const queryClient = useQueryClient()
const { user } = useAuthSession()
const store = useExamPackageStore()

const packageId = computed(() => String(route.params.id ?? ''))
const review = usePackageReview(packageId)
const { pkg, questions, notes, canReview, canDecide, busy, error } = review

const activeIndex = ref(0)
const returnOpen = ref(false)

const items = computed(() => pkg.value?.items ?? [])
const totalPoints = computed(() =>
  items.value.reduce((sum, item) => sum + item.points, 0),
)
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
  { title: 'Bank Soal', href: '#' },
  { title: 'Persetujuan Paket', href: '/exam/package-approvals' },
  { title: pkg.value?.title ?? 'Paket' },
])

function selectItem(index: number) {
  activeIndex.value = index
}

function refreshLists() {
  return queryClient.invalidateQueries({
    queryKey: queryKeys.packages,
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
  <PageCard
    :title="pkg?.title ?? 'Tinjau Paket'"
    back-label="Kembali ke Persetujuan Paket"
    @back="router.push('/exam/package-approvals')"
  >
    <ServiceUnavailable
      v-if="review.loadFailed.value"
      subject="Paket"
      message="Terjadi gangguan saat mengambil data."
      :retry="() => void review.load()"
    />

    <template v-else-if="pkg">
      <PackageReviewAlerts
        :can-review="canReview"
        :wrote-it="wroteIt"
        :error="error"
        :unreadable-count="review.unreadable.value.size"
      />

      <PackageDetailSummary
        class="shrink-0"
        :pkg="pkg"
        :subject-name="store.subjectName(pkg.subjectId)"
        :grade-name="store.gradeName(pkg.gradeId)"
        :total-points="totalPoints"
      />

      <div
        class="grid shrink-0 gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
      >
        <PackageReviewSidebar
          :items="items"
          :active-index="activeIndex"
          @select="selectItem"
        />
        <div class="flex min-w-0 flex-col gap-4">
          <div class="flex flex-wrap items-center gap-2 lg:hidden">
            <Select
              :model-value="String(activeIndex)"
              @update:model-value="(value) => selectItem(Number(value))"
            >
              <SelectTrigger
                class="w-fit min-w-36"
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

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
