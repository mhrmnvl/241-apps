<script setup lang="ts">
import { ref, useId } from 'vue'
import {
  AlertCircle,
  Download,
  FileSpreadsheet,
  Loader2,
  Upload,
} from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { persisSubjectColumns } from '../components/persisSubjectColumns'
import { usePersisReport } from '../composables/usePersisReport'

const id = useId()
const state = usePersisReport()
const fileInput = ref<HTMLInputElement | null>(null)

function onFileChosen(event: Event) {
  if (!(event.target instanceof HTMLInputElement)) return
  const file = event.target.files?.[0]
  if (file) state.uploadPackage(file)
  event.target.value = ''
}

function countsText(counts: Record<string, number>) {
  return Object.entries(counts)
    .map(([category, count]) => `${category} ${count}`)
    .join(', ')
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Rapor Digital PERSIS</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div class="flex flex-wrap items-end gap-3">
          <FloatingLabelField
            label="Kelas"
            :for="`${id}-class`"
            :floating="Boolean(state.classroomId.value)"
            class="w-40"
          >
            <Select v-model="state.classroomId.value">
              <SelectTrigger
                :id="`${id}-class`"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="classroom in state.classrooms.value"
                  :key="classroom.id"
                  :value="classroom.id"
                >
                  {{ classroom.code }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>

          <Button
            variant="outline"
            :disabled="!state.classroomId.value || state.busy.value"
            @click="state.downloadRoster"
          >
            <Loader2
              v-if="state.downloadingRoster.value"
              class="animate-spin"
            />
            <FileSpreadsheet v-else />
            Unduh Daftar Siswa
          </Button>
          <Button
            variant="outline"
            :disabled="!state.classroomId.value || state.busy.value"
            @click="fileInput?.click()"
          >
            <Loader2
              v-if="state.uploading.value"
              class="animate-spin"
            />
            <Upload v-else />
            Unggah Paket (ZIP)
          </Button>
          <input
            ref="fileInput"
            type="file"
            accept=".zip,application/zip"
            class="hidden"
            aria-label="Pilih berkas paket ZIP"
            @change="onFileChosen"
          />
          <Button
            :disabled="!state.status.value?.package || state.busy.value"
            @click="state.downloadFilled"
          >
            <Loader2
              v-if="state.downloadingFilled.value"
              class="animate-spin"
            />
            <Download v-else />
            Unduh Excel Terisi
          </Button>
        </div>

        <p class="text-control text-muted-foreground">
          <template v-if="state.status.value?.package">
            Paket {{ state.status.value.package.packageCode }} sudah diunggah.
          </template>
          <template v-else>
            Buat paket di website Rapor Digital PERSIS memakai daftar siswa di
            atas, lalu unggah ZIP-nya di sini.
          </template>
          Unggah Excel terisi di menu Buat Rapor pada website Rapor Digital
          PERSIS, lalu pratinjau dan finalisasi di sana.
        </p>

        <Alert
          v-if="state.error.value"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>{{ state.error.value }}</AlertDescription>
        </Alert>

        <DataTable
          mobile="cards"
          :columns="persisSubjectColumns"
          :data="state.status.value?.subjects ?? []"
          :is-loading="state.loading.value"
          item-label="mata pelajaran"
          hide-pagination
        />

        <ul
          v-if="state.status.value?.programs.length"
          class="text-control space-y-1"
        >
          <li
            v-for="program in state.status.value.programs"
            :key="program.name"
          >
            <span class="font-medium">{{ program.name }}:</span>
            {{ countsText(program.counts) }}
          </li>
        </ul>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
