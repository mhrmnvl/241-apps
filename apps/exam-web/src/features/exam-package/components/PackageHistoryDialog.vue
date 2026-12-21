<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { examPackageService } from '../services/examPackageService'
import {
  packageStatusLabel,
  statusVariant,
  type ExamPackageSummary,
  type ExamPackageView,
  type PackageReview,
} from '../types'

const props = defineProps<{
  open: boolean
  pkg: ExamPackageSummary
  subjectName: string
  gradeName: string
}>()

const emit = defineEmits<{ 'update:open': [value: boolean] }>()

const dateTimeFormat = new Intl.DateTimeFormat('id-ID', {
  dateStyle: 'medium',
  timeStyle: 'short',
})

const detail = ref<ExamPackageView | null>(null)
const loading = ref(true)
const loadFailed = ref(false)
let active = true

const status = computed(() => detail.value?.status ?? props.pkg.status)
const updatedLabel = computed(() =>
  dateTimeFormat.format(
    new Date(detail.value?.updatedAt ?? props.pkg.updatedAt),
  ),
)
const reviews = computed(() => detail.value?.reviews ?? [])

function reviewLabel(action: PackageReview['action']): string {
  if (action === 'SUBMIT') return 'Diajukan'
  if (action === 'APPROVE') return 'Disetujui'
  return 'Dikembalikan'
}

function reviewVariant(
  action: PackageReview['action'],
): 'secondary' | 'success' | 'destructive' {
  if (action === 'APPROVE') return 'success'
  if (action === 'RETURN') return 'destructive'
  return 'secondary'
}

async function load() {
  loading.value = true
  loadFailed.value = false
  try {
    const loaded = await examPackageService.loadPackage(props.pkg.id)
    if (!active) return
    detail.value = loaded
  } catch {
    if (!active) return
    loadFailed.value = true
  } finally {
    if (active) loading.value = false
  }
}

onMounted(() => {
  void load()
})

onBeforeUnmount(() => {
  active = false
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>{{ pkg.title }}</DialogTitle>
        <DialogDescription>
          Informasi pembaruan dan riwayat tinjauan paket soal.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <dl class="grid grid-cols-2 gap-x-4 gap-y-3 text-control">
          <div>
            <dt class="text-muted-foreground">Mata Pelajaran</dt>
            <dd class="mt-0.5 font-medium">{{ subjectName }}</dd>
          </div>
          <div>
            <dt class="text-muted-foreground">Tingkat</dt>
            <dd class="mt-0.5 font-medium">{{ gradeName }}</dd>
          </div>
          <div>
            <dt class="text-muted-foreground">Status</dt>
            <dd class="mt-1">
              <Badge :variant="statusVariant(status)">
                {{ packageStatusLabel(status) }}
              </Badge>
            </dd>
          </div>
          <div>
            <dt class="text-muted-foreground">Diperbarui</dt>
            <dd class="mt-0.5 font-medium normal-nums">
              {{ updatedLabel }}
            </dd>
          </div>
        </dl>

        <div class="space-y-2 border-t pt-3">
          <h3 class="text-control font-medium text-muted-foreground">
            Riwayat Tinjauan
          </h3>
          <p
            v-if="loading"
            class="text-control text-muted-foreground"
            role="status"
          >
            Memuat riwayat tinjauan…
          </p>
          <Alert
            v-else-if="loadFailed"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription class="flex items-center justify-between gap-3">
              <span>Gagal memuat riwayat tinjauan.</span>
              <Button
                variant="outline"
                size="sm"
                @click="load()"
              >
                Coba lagi
              </Button>
            </AlertDescription>
          </Alert>
          <p
            v-else-if="reviews.length === 0"
            class="text-control text-muted-foreground"
          >
            Belum ada riwayat tinjauan.
          </p>
          <ul
            v-else
            class="space-y-2"
          >
            <li
              v-for="review in reviews"
              :key="review.id"
              class="rounded-md border px-3 py-2 text-control"
            >
              <div class="flex flex-wrap items-center justify-between gap-2">
                <Badge :variant="reviewVariant(review.action)">
                  {{ reviewLabel(review.action) }}
                </Badge>
                <span class="text-muted-foreground normal-nums">
                  {{ dateTimeFormat.format(new Date(review.createdAt)) }}
                </span>
              </div>
              <p
                v-if="review.note"
                class="mt-1.5 whitespace-pre-wrap text-muted-foreground"
              >
                {{ review.note }}
              </p>
            </li>
          </ul>
        </div>
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
