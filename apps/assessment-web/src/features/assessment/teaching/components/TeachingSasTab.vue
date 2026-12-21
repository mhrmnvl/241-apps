<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { FileCheck2, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyContent,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { AssessmentItem } from '@/features/assessment/assessment-item'
import TeachingItemDialog from './TeachingItemDialog.vue'
import TeachingScorePanel from './TeachingScorePanel.vue'

const props = defineProps<{
  teachingAssignmentId: string
  items: AssessmentItem[]
  loading: boolean
  defaultKktp?: number | null
  showBack?: boolean
}>()

const emit = defineEmits<{ refresh: []; back: [] }>()

const { can } = useRoleGuard()
const canCreate = computed(() => can('assessment-items.create'))
const dialogOpen = ref(false)
const selectedSasId = ref<string>('')

function handleCreated(saved: AssessmentItem) {
  selectedSasId.value = saved.id
  emit('refresh')
}

watch(
  () => props.items,
  (list) => {
    if (!list.some((item) => item.id === selectedSasId.value)) {
      selectedSasId.value = list[0]?.id ?? ''
    }
  },
  { immediate: true },
)

const activeSas = computed(
  () =>
    props.items.find((item) => item.id === selectedSasId.value) ??
    props.items[0] ??
    null,
)
</script>

<template>
  <Card
    gap="none"
    class="flex min-h-0 flex-1 flex-col overflow-hidden"
  >
    <CardHeader standard>
      <div class="flex min-w-0 items-center gap-3">
        <BackButton
          v-if="showBack"
          label="Kembali ke Penilaian"
          @click="emit('back')"
        />
        <CardTitle size="md">
          {{ activeSas?.name ?? 'Penilaian ASAS' }}
        </CardTitle>
      </div>
      <Select
        v-if="items.length > 1"
        v-model="selectedSasId"
      >
        <SelectTrigger class="w-56">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="item in items"
            :key="item.id"
            :value="item.id"
          >
            {{ item.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </CardHeader>

    <CardContent
      v-if="loading || !activeSas"
      variant="standard"
    >
      <div
        v-if="loading"
        class="space-y-2"
      >
        <Skeleton
          v-for="n in 5"
          :key="n"
          class="h-9 w-full rounded-md"
        />
      </div>

      <Empty v-else>
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <FileCheck2 class="size-4" />
          </EmptyMedia>
          <EmptyTitle>Belum ada penilaian ASAS</EmptyTitle>
        </EmptyHeader>
        <EmptyContent v-if="canCreate">
          <Button @click="dialogOpen = true">
            <Plus />
            Buat Penilaian ASAS
          </Button>
        </EmptyContent>
      </Empty>
    </CardContent>

    <TeachingScorePanel
      v-else
      :assessment-item-id="activeSas.id"
      @saved="emit('refresh')"
    />
  </Card>

  <TeachingItemDialog
    v-model:open="dialogOpen"
    :teaching-assignment-id="teachingAssignmentId"
    mode="sas"
    :default-kktp="defaultKktp"
    @saved="handleCreated"
  />
</template>
