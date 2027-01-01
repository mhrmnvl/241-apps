<script setup lang="ts">
import { RouterLink } from 'vue-router'
import {
  ConfirmButton,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import SetupCopyDialog from '../components/SetupCopyDialog.vue'
import { useAcademicYearSetup } from '../composables/useAcademicYearSetup'

const {
  years,
  latest,
  canRead,
  options,
  sourceId,
  targetId,
  source,
  target,
  status,
  steps,
  canCopy,
  pending,
  selection,
  saved,
  error,
  result,
  close,
  run,
  start,
} = useAcademicYearSetup()
</script>

<template>
  <PageCard title="Siapkan Tahun Ajaran">
    <p
      v-if="!canRead"
      role="alert"
    >
      Anda perlu akses baca tahun ajaran untuk memilih tahun asal dan tujuan.
    </p>
    <ServiceUnavailable
      v-else-if="years.isError.value"
      subject="Tahun ajaran"
      message="Gagal mengambil daftar tahun ajaran."
      :retry="() => void years.refetch()"
      :is-retrying="years.isFetching.value"
    />
    <p
      v-else-if="years.isLoading.value"
      role="status"
    >
      Memuat tahun ajaran…
    </p>
    <p v-else-if="options.length < 2">
      Buat tahun ajaran baru terlebih dahulu di
      <RouterLink
        class="font-medium text-primary underline"
        to="/academic/academic-year"
        >Tahun Ajaran</RouterLink
      >.
    </p>
    <template v-else>
      <div class="flex flex-wrap gap-3">
        <SelectFilter
          v-model="sourceId"
          label="Dari"
          :options="options.filter((option) => option.value !== targetId)"
          :disabled="pending"
        />
        <SelectFilter
          v-model="targetId"
          label="Ke"
          :options="options"
          :disabled="pending"
        />
      </div>
      <p
        v-if="latest?.isActive"
        class="mt-3 text-sm"
      >
        Tahun ajaran sesudah {{ latest.name }} belum dibuat. Buat di
        <RouterLink
          class="font-medium text-primary underline"
          to="/academic/academic-year"
          >Tahun Ajaran</RouterLink
        >.
      </p>
      <p
        v-if="!target || !source"
        class="py-3 text-sm"
      >
        Pilih dua tahun ajaran yang berbeda.
      </p>
      <ServiceUnavailable
        v-else-if="status.isError.value"
        subject="Persiapan tahun ajaran"
        message="Gagal mengambil data persiapan."
        :retry="() => void status.refetch()"
        :is-retrying="status.isFetching.value"
      />
      <p
        v-else-if="status.isPending.value"
        role="status"
      >
        Memuat persiapan…
      </p>
      <ol
        v-else
        class="mt-4 divide-y"
      >
        <li
          v-for="(step, index) in steps"
          :key="step.title"
          class="flex flex-col gap-3 py-4 sm:flex-row sm:items-center sm:justify-between"
        >
          <div class="min-w-0 space-y-1 text-sm">
            <div class="flex flex-wrap items-center gap-2">
              <h2 class="font-semibold">{{ index + 1 }}. {{ step.title }}</h2>
              <Badge :variant="step.done ? 'success' : 'warning'">{{
                step.done ? 'Selesai' : 'Belum selesai'
              }}</Badge>
            </div>
            <p class="text-muted-foreground">
              {{ step.sentence }} {{ canCopy(step.part) ? step.blocker : '' }}
            </p>
            <div
              class="flex flex-wrap gap-x-3 text-primary underline underline-offset-2"
            >
              <RouterLink :to="step.href">{{
                index === 3
                  ? 'Kenaikan Kelas'
                  : index === 7
                    ? 'Tahun Ajaran'
                    : `Buka ${step.title}`
              }}</RouterLink>
              <RouterLink
                v-if="index === 3"
                to="/academic/graduation"
                >Kelulusan</RouterLink
              >
              <RouterLink
                v-if="step.part === 'CURRICULA'"
                to="/academic/grade"
                >Atur kurikulum tingkat</RouterLink
              >
            </div>
          </div>
          <template v-if="canCopy(step.part)">
            <ConfirmButton
              v-if="step.part === 'CLASSROOMS'"
              variant="outline"
              size="sm"
              :disabled="pending || !!step.blocker"
              :title="`Salin Kelas ke ${target.name}?`"
              :description="`Semua kelas ${source.name} dibuat juga di tahun ajaran tujuan. Kelas yang sudah ada dilewati.`"
              confirm-label="Salin Kelas"
              @confirm="start(step)"
              >Salin dari {{ source.name }}</ConfirmButton
            >
            <Button
              v-else
              variant="outline"
              size="sm"
              :disabled="pending || !!step.blocker"
              @click="start(step)"
              >Salin dari {{ source.name }}</Button
            >
          </template>
        </li>
      </ol>
    </template>
    <template #dialogs>
      <SetupCopyDialog
        v-if="selection && source && target && canCopy(selection.part)"
        :title="selection.title"
        :source="source.name"
        :target="target.name"
        :pending="pending"
        :saved="saved"
        :result="result"
        :error="error"
        @close="close"
        @preview="run(true)"
        @save="run(false)"
      />
    </template>
  </PageCard>
</template>
