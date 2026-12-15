<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useRoute } from 'vue-router'
import { FileDown, FileOutput, FileUp } from '@lucide/vue'
import { AppCombobox } from '@mts241alikhlash/ui'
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
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import RdmDownloadCard from '../components/RdmDownloadCard.vue'
import RdmFillPanel from '../components/RdmFillPanel.vue'
import RdmImportPanel from '../components/RdmImportPanel.vue'
import { useScoreExport } from '../composables/useScoreExport'
import type { RdmKind } from '../types'

const route = useRoute()
const filterId = useId()
const exp = useScoreExport()

const kind = computed<RdmKind>(() =>
  route.meta.exportKind === 'sas' ? 'sas' : 'sumatif',
)
const pageName = computed(() =>
  kind.value === 'sas' ? 'Ekspor Nilai' : 'Impor/Ekspor Nilai',
)

const tab = ref<'import' | 'export' | 'fill'>('import')

watch(
  kind,
  (value) => {
    tab.value = value === 'sas' ? 'fill' : 'import'
  },
  { immediate: true },
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">{{ pageName }}</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto"
      >
        <div
          class="flex flex-col gap-2 sm:flex-row sm:items-end sm:gap-0 sm:[&>*:not(:first-child)]:-ml-px sm:[&>*:not(:first-child)_:is(button,input)]:rounded-l-none sm:[&>*:not(:last-child)_:is(button,input)]:rounded-r-none sm:[&>*:focus-within]:z-10"
        >
          <AcademicPeriodFilter
            v-model:semester-id="exp.semesterId.value"
            :semesters="exp.semesters.value"
          />

          <FloatingLabelField
            label="Tingkat"
            :for="`${filterId}-grade`"
            class="w-fit min-w-28"
            floating
          >
            <Select v-model="exp.gradeId.value">
              <SelectTrigger
                :id="`${filterId}-grade`"
                class="w-full"
              >
                <SelectValue placeholder="Pilih tingkat" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="g in exp.gradeOptions.value"
                  :key="g.value"
                  :value="g.value"
                >
                  {{ g.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>

          <FloatingLabelField
            label="Kelas"
            :for="`${filterId}-classroom`"
            class="w-fit min-w-28"
            floating
          >
            <Select
              v-model="exp.classroomId.value"
              :disabled="exp.gradeId.value === ''"
            >
              <SelectTrigger
                :id="`${filterId}-classroom`"
                class="w-full"
              >
                <SelectValue placeholder="Pilih kelas" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="c in exp.classroomOptions.value"
                  :key="c.value"
                  :value="c.value"
                >
                  {{ c.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>

          <FloatingLabelField
            label="Mata Pelajaran"
            :for="`${filterId}-subject`"
            class="w-56 shrink-0"
            floating
          >
            <AppCombobox
              v-model="exp.subjectId.value"
              :clearable="false"
              :options="exp.subjectOptions.value"
              :disabled="exp.classroomId.value === ''"
              placeholder="Pilih mapel"
              search-placeholder="Cari mata pelajaran..."
              empty-text="Mata pelajaran tidak ditemukan."
            />
          </FloatingLabelField>
        </div>

        <div
          v-if="exp.selected.value"
          class="flex flex-col gap-4"
        >
          <div class="rounded-lg border">
            <Tabs
              v-model="tab"
              class="border-b p-3"
            >
              <TabsList
                class="grid w-full"
                :class="kind === 'sumatif' ? 'grid-cols-3' : 'grid-cols-1'"
              >
                <template v-if="kind === 'sumatif'">
                  <TabsTrigger value="import">
                    <FileUp class="size-4" />
                    Impor Nilai
                  </TabsTrigger>
                  <TabsTrigger value="export">
                    <FileDown class="size-4" />
                    Ekspor Nilai
                  </TabsTrigger>
                </template>
                <TabsTrigger value="fill">
                  <FileOutput class="size-4" />
                  Isi Template RDM
                </TabsTrigger>
              </TabsList>
            </Tabs>
            <RdmImportPanel
              v-if="tab === 'import' && kind === 'sumatif'"
              :key="exp.selected.value.assignment.id"
              :open="true"
              :teaching-assignment-id="exp.selected.value.assignment.id"
            />
            <RdmDownloadCard
              v-else-if="tab === 'export' && kind === 'sumatif'"
              :key="exp.selected.value.assignment.id"
              :teaching-assignment-id="exp.selected.value.assignment.id"
            />
            <RdmFillPanel
              v-else
              :key="exp.selected.value.assignment.id"
              :open="true"
              :teaching-assignment-id="exp.selected.value.assignment.id"
              :kind="kind"
            />
          </div>
        </div>
        <p
          v-else
          class="text-muted-foreground py-12 text-center"
        >
          {{ exp.hint.value }}
        </p>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
