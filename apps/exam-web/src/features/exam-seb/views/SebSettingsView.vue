<script setup lang="ts">
import { Plus, Wand2 } from '@lucide/vue'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader
        standard
        class="flex min-h-[var(--control-h-lg,2.25rem)] flex-wrap items-center justify-between gap-2 px-4 py-2"
      >
        <CardTitle
          size="lg"
          class="truncate"
        >
          Konfigurasi Safe Exam Browser
        </CardTitle>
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
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto"
      >
        <p class="text-sm text-muted-foreground">
          Siswa hanya bisa memulai ujian web dari Safe Exam Browser yang memakai
          salah satu konfigurasi aktif.
        </p>

        <div
          v-if="error !== null"
          role="alert"
          class="space-y-3 rounded-md border p-4"
        >
          <p class="text-sm">{{ error }}</p>
          <Button
            variant="outline"
            @click="load"
          >
            Coba lagi
          </Button>
        </div>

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
          Belum ada konfigurasi. Klik Buat konfigurasi, atau unggah berkas .seb
          dari SEB Config Tool.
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
      </CardContent>
    </Card>

    <SebAddDialog
      v-model:open="addOpen"
      @saved="onSaved"
    />

    <SebGenerateDialog
      v-model:open="generateOpen"
      @saved="onSaved"
    />

    <AlertDialog
      :open="deleteTarget !== null"
      @update:open="(value: boolean) => !value && (deleteTarget = null)"
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus konfigurasi?</AlertDialogTitle>
          <AlertDialogDescription>
            Berkas .seb dan kuncinya dihapus. Siswa yang memakai konfigurasi ini
            tidak bisa lagi memulai ujian dari Safe Exam Browser tersebut.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Batal</AlertDialogCancel>
          <AlertDialogAction
            :disabled="deleting"
            data-test="seb-delete-confirm"
            @click="confirmDelete"
          >
            Hapus
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
