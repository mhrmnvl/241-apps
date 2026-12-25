<script setup lang="ts">
import {
  ConfirmDialog,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Plus, Wand2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import SebAddDialog from '../components/SebAddDialog.vue'
import SebConfigTable from '../components/SebConfigTable.vue'
import SebGenerateDialog from '../components/SebGenerateDialog.vue'
import { useSebSettings } from '../composables/useSebSettings'

const {
  configs,
  loading,
  error,
  addOpen,
  generateOpen,
  deleteTarget,
  deleting,
  testing,
  testMessage,
  load,
  onSaved,
  toggleActive,
  confirmDelete,
  runTest,
} = useSebSettings()
</script>

<template>
  <PageCard title="Konfigurasi Safe Exam Browser">
    <template #actions>
      <div class="flex flex-wrap gap-2">
        <Button
          size="sm"
          data-test="seb-generate"
          @click="generateOpen = true"
        >
          <Wand2 aria-hidden="true" />
          Buat konfigurasi
        </Button>
        <Button
          size="sm"
          variant="outline"
          data-test="seb-add"
          @click="addOpen = true"
        >
          <Plus aria-hidden="true" />
          Unggah .seb
        </Button>
      </div>
    </template>

    <p class="text-sm text-muted-foreground">
      Siswa hanya bisa memulai ujian web dari Safe Exam Browser yang memakai
      salah satu konfigurasi aktif.
    </p>

    <ServiceUnavailable
      v-if="error !== null"
      :message="error"
      :retry="load"
    />

    <p
      v-else-if="loading"
      class="text-sm text-muted-foreground"
    >
      Memuat konfigurasi…
    </p>

    <p
      v-else-if="configs.length === 0"
      class="text-sm text-muted-foreground"
    >
      Belum ada konfigurasi. Klik Buat konfigurasi, atau unggah berkas .seb dari
      SEB Config Tool.
    </p>

    <SebConfigTable
      v-else
      :configs="configs"
      @toggle-active="toggleActive"
      @request-delete="deleteTarget = $event"
    />

    <div class="space-y-2 border-t pt-4">
      <Button
        variant="outline"
        :disabled="testing"
        data-test="seb-test"
        @click="runTest"
      >
        Uji konfigurasi
      </Button>
      <p
        v-if="testMessage !== null"
        role="status"
        class="text-sm"
      >
        {{ testMessage }}
      </p>
    </div>

    <template #dialogs>
      <SebAddDialog
        v-model:open="addOpen"
        @saved="onSaved"
      />

      <SebGenerateDialog
        v-model:open="generateOpen"
        @saved="onSaved"
      />

      <ConfirmDialog
        :open="deleteTarget !== null"
        title="Hapus konfigurasi?"
        description="Berkas .seb dan kuncinya dihapus. Siswa yang memakai konfigurasi ini tidak bisa lagi memulai ujian dari Safe Exam Browser tersebut."
        confirm-label="Hapus"
        :busy="deleting"
        destructive
        data-test="seb-delete-confirm"
        @update:open="(value: boolean) => !value && (deleteTarget = null)"
        @confirm="confirmDelete"
      />
    </template>
  </PageCard>
</template>
