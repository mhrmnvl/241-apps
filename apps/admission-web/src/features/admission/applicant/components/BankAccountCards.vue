<script setup lang="ts">
import { Copy } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { toast } from 'vue-sonner'
import type { FormOptionsDto } from '../../shared/types'

defineProps<{
  accounts: FormOptionsDto['bankAccounts']
  selectedId: string
  errorMessage?: string
}>()

const emit = defineEmits<{ select: [id: string] }>()

async function copyNumber(value: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(value)
    toast.success('Nomor rekening disalin.')
  } catch {
    toast.error('Gagal menyalin nomor rekening.')
  }
}
</script>

<template>
  <fieldset class="space-y-2">
    <legend class="text-control font-medium">
      Rekening tujuan <span class="text-destructive">*</span>
    </legend>
    <p
      v-if="accounts.length === 0"
      class="text-control text-muted-foreground"
    >
      Rekening tujuan belum tersedia. Hubungi panitia PPDB.
    </p>
    <div
      v-else
      role="radiogroup"
      aria-label="Rekening tujuan"
      class="grid gap-2 sm:grid-cols-2"
    >
      <div
        v-for="account in accounts"
        :key="account.id"
        class="flex min-w-0 items-start gap-2"
      >
        <label
          class="flex min-h-[var(--control-h-lg,2.25rem)] min-w-0 flex-1 cursor-pointer items-start gap-3 rounded-md border p-3 text-control has-[:checked]:border-primary has-[:checked]:bg-primary/5"
        >
          <input
            type="radio"
            name="bankAccountId"
            class="mt-1"
            :value="account.id"
            :checked="selectedId === account.id"
            @change="emit('select', account.id)"
          />
          <span class="min-w-0 flex-1 space-y-0.5">
            <span class="block font-medium">{{ account.bankName }}</span>
            <span class="block break-all">{{ account.accountNumber }}</span>
            <span class="block text-muted-foreground">
              a.n. {{ account.accountHolder }}
            </span>
          </span>
        </label>
        <Button
          type="button"
          variant="ghost"
          size="icon"
          class="shrink-0"
          :aria-label="`Salin nomor rekening ${account.bankName}`"
          @click="copyNumber(account.accountNumber)"
        >
          <Copy class="size-4" />
        </Button>
      </div>
    </div>
    <p
      v-if="errorMessage"
      class="text-control text-destructive"
    >
      {{ errorMessage }}
    </p>
  </fieldset>
</template>
