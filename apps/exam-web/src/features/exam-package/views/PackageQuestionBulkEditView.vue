<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ChevronDown } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader
        standard
        class="px-2"
      >
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke paket"
            @click="router.push(`/exam/packages/${packageId}`)"
          />
          <CardTitle size="lg">Ubah Soal Massal</CardTitle>
        </div>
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
      </CardHeader>

      <CardContent
        v-if="!loading"
        variant="standard"
        class="flex min-h-0 flex-1 flex-col gap-2 overflow-auto"
      >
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
      </CardContent>

      <CardFooter
        v-if="!loading && canEdit && cards.length > 0"
        class="justify-end px-2"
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
      </CardFooter>
    </Card>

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
  </div>
</template>
