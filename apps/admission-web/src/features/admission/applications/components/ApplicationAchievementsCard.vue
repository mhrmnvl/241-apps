<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { FileText } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { PreviewableFile } from '../../shared/types'
import type { ApplicationReviewDto } from '../types'

defineProps<{
  achievements: ApplicationReviewDto['achievements']
  scholarships: ApplicationReviewDto['scholarships']
}>()

const emit = defineEmits<{ preview: [file: PreviewableFile] }>()
</script>

<template>
  <div class="space-y-4">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="md">Prestasi</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="text-control"
      >
        <p
          v-if="achievements.length === 0"
          class="text-muted-foreground"
        >
          Tidak ada catatan prestasi.
        </p>
        <ul
          v-else
          class="divide-y"
        >
          <li
            v-for="item in achievements"
            :key="item.id"
            class="flex flex-wrap items-center justify-between gap-2 py-2"
          >
            <div>
              <p class="font-medium">
                {{ item.competitionName }} ({{ item.year }})
              </p>
              <p class="text-xs text-muted-foreground">
                Peringkat {{ item.rank ?? '-' }}
                <span v-if="item.organizer">· {{ item.organizer }}</span>
              </p>
            </div>
            <Button
              v-if="item.file"
              variant="outline"
              size="sm"
              @click="emit('preview', item.file)"
            >
              <FileText class="size-3.5" />
              Lampiran
            </Button>
          </li>
        </ul>
      </CardContent>
    </Card>

    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="md">Beasiswa / Bantuan</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="text-control"
      >
        <p
          v-if="scholarships.length === 0"
          class="text-muted-foreground"
        >
          Tidak ada catatan beasiswa.
        </p>
        <ul
          v-else
          class="divide-y"
        >
          <li
            v-for="item in scholarships"
            :key="item.id"
            class="flex flex-wrap items-center justify-between gap-2 py-2"
          >
            <div>
              <p class="font-medium">
                {{ item.scholarshipName }} ({{ item.year }})
              </p>
              <p class="text-xs text-muted-foreground">
                {{ item.providerName ?? '-' }}
                <span v-if="item.kipNumber">· KIP {{ item.kipNumber }}</span>
                <span v-if="item.amount != null">
                  · {{ formatRupiah(item.amount) }}
                </span>
              </p>
            </div>
            <Button
              v-if="item.file"
              variant="outline"
              size="sm"
              @click="emit('preview', item.file)"
            >
              <FileText class="size-3.5" />
              Lampiran
            </Button>
          </li>
        </ul>
      </CardContent>
    </Card>
  </div>
</template>
