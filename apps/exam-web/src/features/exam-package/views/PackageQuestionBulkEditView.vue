<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ChevronDown } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import BulkEditFooterAndSheet from '../components/BulkEditFooterAndSheet.vue'
import BulkEditQuestionCard from '../components/BulkEditQuestionCard.vue'
import DraftCardList from '../components/DraftCardList.vue'
import { usePackageBuilder } from '../composables/usePackageBuilder'
import { usePackageBulkEdit } from '../composables/usePackageBulkEdit'

const route = useRoute()
const router = useRouter()

const packageId = computed(() => String(route.params.id ?? ''))
const builder = usePackageBuilder(packageId)
const { pkg, canEdit, loading } = builder
const sheetOpen = ref(false)

const {
  cards,
  activeIndex,
  activeCard,
  dirtyCount,
  saving,
  formError,
  isChanged,
  loadCards,
  snippetOf,
  selectCard,
  addPoints,
  setDraft,
  resetAll,
  save,
} = usePackageBulkEdit(packageId)

useBreadcrumbs(() => [
  { title: 'Paket Soal', href: '/exam/packages' },
  {
    title: pkg.value?.title ?? 'Paket',
    href: `/exam/packages/${packageId.value}`,
  },
  { title: 'Ubah Soal Massal' },
])

async function init() {
  await builder.load()
  if (builder.notFound.value) {
    await router.replace('/exam/packages')
    return
  }
  await loadCards()
}

watch(packageId, init)
onMounted(init)
</script>

<template>
  <PageCard
    title="Ubah Soal Massal"
    back-label="Kembali ke paket"
    @back="router.push(`/exam/packages/${packageId}`)"
  >
    <template #actions>
      <Button
        v-if="!loading && canEdit"
        class="lg:hidden"
        :disabled="saving"
        @click="sheetOpen = true"
      >
        <span class="truncate">
          Soal {{ activeIndex + 1 }} dari {{ cards.length }}
        </span>
        <ChevronDown class="ml-1 size-3 shrink-0" />
      </Button>
    </template>

    <template v-if="!loading">
      <div
        v-if="!canEdit"
        class="rounded-md border bg-muted/30 p-3 text-control"
        role="status"
      >
        Paket ini tidak bisa diubah, jadi soal tidak bisa disunting.
      </div>

      <p
        v-else-if="pkg?.items.length === 0"
        class="text-control text-muted-foreground"
      >
        Paket ini belum berisi soal.
      </p>

      <div
        v-else-if="cards.length > 0"
        class="grid gap-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
      >
        <Card
          gap="none"
          class="hidden min-w-0 lg:flex"
        >
          <CardHeader
            standard
            class="px-2"
          >
            <CardTitle size="md">Daftar soal</CardTitle>
            <span class="text-control text-muted-foreground">
              {{ dirtyCount }} diubah
            </span>
          </CardHeader>
          <CardContent
            variant="flush"
            class="max-h-[60vh] overflow-y-auto"
          >
            <DraftCardList
              :cards="cards"
              :active-index="activeIndex"
              :snippet-of="snippetOf"
              @select="selectCard"
              @remove="() => undefined"
            />
          </CardContent>
        </Card>

        <div class="flex min-w-0 flex-col gap-2">
          <BulkEditQuestionCard
            v-if="activeCard"
            :card="activeCard"
            :active-index="activeIndex"
            :total="cards.length"
            :changed="isChanged(activeCard)"
            @update-draft="setDraft"
            @update-points="addPoints"
          />
        </div>
      </div>

      <p
        v-if="formError"
        class="text-control text-destructive"
        role="alert"
      >
        {{ formError }}
      </p>
    </template>

    <template
      v-if="!loading && canEdit && cards.length > 0"
      #footer
    >
      <Button
        v-if="dirtyCount > 0"
        variant="outline"
        type="button"
        :disabled="saving"
        @click="resetAll"
      >
        Batalkan perubahan
      </Button>
      <Button
        type="button"
        :disabled="saving || dirtyCount === 0"
        @click="save"
      >
        {{ saving ? 'Menyimpan…' : `Simpan ${dirtyCount} soal` }}
      </Button>
    </template>

    <template #dialogs>
      <BulkEditFooterAndSheet
        v-if="!loading && canEdit && cards.length > 0"
        v-model:sheet-open="sheetOpen"
        :dirty-count="dirtyCount"
        :saving="saving"
        :cards="cards"
        :active-index="activeIndex"
        :snippet-of="snippetOf"
        @back="router.push(`/exam/packages/${packageId}`)"
        @reset-all="resetAll"
        @save="save"
        @select="selectCard"
      />
    </template>
  </PageCard>
</template>
