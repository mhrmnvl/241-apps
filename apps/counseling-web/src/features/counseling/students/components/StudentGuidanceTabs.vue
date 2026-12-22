<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { LETTER_STATUS_LABELS, LETTER_STATUS_VARIANTS } from '@/shared/labels'
import type { StudentGuidanceProfile } from '../types'
import { createProfileCaseColumns } from './profileCaseColumns'
import { createProfileGatePassColumns } from './profileGatePassColumns'
import { createProfileIncidentColumns } from './profileIncidentColumns'
import { createProfileLetterColumns } from './profileLetterColumns'

defineProps<{
  profile: StudentGuidanceProfile
}>()

const activeTab = useQueryState(
  'tab',
  queryEnum(
    ['incidents', 'letters', 'cases', 'gate-passes'] as const,
    'incidents',
  ),
)

const incidentColumns = computed(() => createProfileIncidentColumns())
const letterColumns = computed(() => createProfileLetterColumns())
const caseColumns = computed(() => createProfileCaseColumns())
const gatePassColumns = computed(() => createProfileGatePassColumns())
</script>

<template>
  <Tabs v-model="activeTab">
    <TabsList>
      <TabsTrigger value="incidents">
        Pelanggaran & Kesiangan ({{ profile.incidents.length }})
      </TabsTrigger>
      <TabsTrigger value="letters">
        Surat Internal & SP ({{ profile.letters.length }})
      </TabsTrigger>
      <TabsTrigger value="cases">
        Kasus Konseling ({{ profile.cases.length }})
      </TabsTrigger>
      <TabsTrigger value="gate-passes">
        Izin Keluar-Masuk ({{ profile.gatePasses.length }})
      </TabsTrigger>
    </TabsList>

    <TabsContent
      value="incidents"
      class="mt-4"
    >
      <DataTable
        mobile="cards"
        :columns="incidentColumns"
        :data="profile.incidents"
        hide-pagination
        hide-per-page
        item-label="kejadian"
      >
        <template #empty>
          <DataTableEmpty
            message="Belum ada catatan pelanggaran atau kesiangan."
          />
        </template>
      </DataTable>
    </TabsContent>

    <TabsContent
      value="letters"
      class="mt-4 space-y-4"
    >
      <Card
        gap="none"
        class="shadow-none"
      >
        <CardHeader standard>
          <CardTitle size="md">Riwayat Surat Peringatan (SP)</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <p
            v-if="profile.warningHistory.length === 0"
            class="text-sm text-muted-foreground"
          >
            Belum ada riwayat Surat Peringatan.
          </p>
          <div
            v-else
            class="space-y-2"
          >
            <div
              v-for="item in profile.warningHistory"
              :key="item.id"
              class="flex flex-wrap items-center justify-between gap-2 rounded-md border p-3"
            >
              <div class="space-y-0.5">
                <p class="text-sm font-medium">
                  SP {{ item.warningLevel ?? '-' }} · {{ item.subject }}
                </p>
                <p class="text-xs text-muted-foreground tabular-nums">
                  {{ item.letterNumber ?? 'Belum bernomor' }} ·
                  {{ formatDate(item.letterDate) }}
                  {{
                    item.academicYearLabel ? `· ${item.academicYearLabel}` : ''
                  }}
                </p>
              </div>
              <Badge :variant="LETTER_STATUS_VARIANTS[item.status]">
                {{ LETTER_STATUS_LABELS[item.status] }}
              </Badge>
            </div>
          </div>
        </CardContent>
      </Card>

      <DataTable
        mobile="cards"
        :columns="letterColumns"
        :data="profile.letters"
        hide-pagination
        hide-per-page
        item-label="surat"
      >
        <template #empty>
          <DataTableEmpty message="Belum ada riwayat surat internal." />
        </template>
      </DataTable>
    </TabsContent>

    <TabsContent
      value="cases"
      class="mt-4"
    >
      <DataTable
        mobile="cards"
        :columns="caseColumns"
        :data="profile.cases"
        hide-pagination
        hide-per-page
        item-label="kasus"
      >
        <template #empty>
          <DataTableEmpty message="Belum ada kasus konseling tercatat." />
        </template>
      </DataTable>
    </TabsContent>

    <TabsContent
      value="gate-passes"
      class="mt-4"
    >
      <DataTable
        mobile="cards"
        :columns="gatePassColumns"
        :data="profile.gatePasses"
        hide-pagination
        hide-per-page
        item-label="izin"
      >
        <template #empty>
          <DataTableEmpty message="Belum ada catatan izin keluar-masuk." />
        </template>
      </DataTable>
    </TabsContent>
  </Tabs>
</template>
