<script setup lang="ts">
import { FileText } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { RouterLink } from 'vue-router'

defineProps<{
  isAdminForm: boolean
  isAdmin: boolean
  loadFailed?: boolean
}>()

defineEmits<{ retry: [] }>()
</script>

<template>
  <div class="flex min-h-[60vh] items-center justify-center p-6">
    <Card class="w-full max-w-md text-center">
      <CardContent
        v-if="loadFailed"
        role="alert"
        class="space-y-4 p-4"
      >
        <p class="text-control text-destructive">Gagal memuat formulir.</p>
        <Button
          variant="outline"
          @click="$emit('retry')"
        >
          Coba lagi
        </Button>
      </CardContent>
      <CardContent
        v-else
        class="space-y-4 p-4"
      >
        <FileText class="mx-auto size-8 text-muted-foreground" />
        <h2 class="text-lg font-medium tracking-tight">
          Formulir belum tersedia
        </h2>
        <p class="text-balance text-control text-muted-foreground">
          {{
            isAdminForm
              ? 'Data pendaftar tidak ditemukan.'
              : isAdmin
                ? 'Akun admin tidak memiliki formulir pendaftaran pribadi.'
                : 'Belum ada formulir pendaftaran yang terhubung dengan akun ini.'
          }}
        </p>
        <Button as-child>
          <RouterLink :to="isAdmin ? '/admin/applicants' : '/registration'">
            {{ isAdmin ? 'Buka Daftar Pendaftar' : 'Kembali ke Dasbor' }}
          </RouterLink>
        </Button>
      </CardContent>
    </Card>
  </div>
</template>
