import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import {
  extractFinanceError,
  extractFinanceErrorCode,
} from '../../shared/format'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  CashTransactionItem,
  CreateCashTransactionPayload,
  UpdateCashTransactionPayload,
} from '../../shared/types'
import { transactionsService } from '../services/transactionsService'

export function useTransactionMutations() {
  const queryClient = useQueryClient()

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [
      ['finance', 'transactions'],
    ])
  }

  async function uploadOptionalProof(
    tx: CashTransactionItem,
    proofFile: File | null | undefined,
    partialErrorMessage: string,
  ): Promise<{ transaction: CashTransactionItem; proofFailed: boolean }> {
    if (!proofFile) return { transaction: tx, proofFailed: false }
    try {
      return {
        transaction: await transactionsService.uploadProof(tx.id, proofFile),
        proofFailed: false,
      }
    } catch (uploadError: unknown) {
      await invalidateAll()
      toast.error(extractFinanceError(uploadError, partialErrorMessage))
      return { transaction: tx, proofFailed: true }
    }
  }

  const createMutation = useMutation({
    mutationFn: async ({
      payload,
      proofFile,
    }: {
      payload: CreateCashTransactionPayload
      proofFile?: File | null
    }) =>
      uploadOptionalProof(
        await transactionsService.create(payload),
        proofFile,
        'Transaksi disimpan, namun bukti gagal diunggah.',
      ),
    onSuccess: async ({ transaction, proofFailed }) => {
      if (proofFailed) return
      toast.success(
        `Transaksi ${transaction.documentNumber} berhasil disimpan.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      if (
        extractFinanceErrorCode(error) === 'OVER_BUDGET_CONFIRMATION_REQUIRED'
      ) {
        return
      }
      toast.error(extractFinanceError(error, 'Gagal menyimpan transaksi kas.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: async ({
      id,
      payload,
      proofFile,
    }: {
      id: string
      payload: UpdateCashTransactionPayload
      proofFile?: File | null
    }) =>
      uploadOptionalProof(
        await transactionsService.update(id, payload),
        proofFile,
        'Transaksi diperbarui, namun bukti gagal diunggah.',
      ),
    onSuccess: async ({ transaction, proofFailed }) => {
      if (proofFailed) return
      toast.success(
        `Transaksi ${transaction.documentNumber} berhasil diperbarui.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        extractFinanceError(error, 'Gagal memperbarui transaksi kas.'),
      )
    },
  })

  return { createMutation, updateMutation }
}
