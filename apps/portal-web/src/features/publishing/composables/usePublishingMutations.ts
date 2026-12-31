import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { PublishableItem, PublishingFeature, VersionBody } from '../types'

export function usePublishingMutations<Item extends PublishableItem, Body>({
  api,
  queryKey,
  noun,
}: PublishingFeature<Item, Body>) {
  const queryClient = useQueryClient()

  function useStep<Input, Output>(
    run: (input: Input) => Promise<Output>,
    done: string,
    failed: string,
  ) {
    return useMutation({
      mutationFn: (input: Input) => run(input),
      onSuccess: () => {
        toast.success(`${noun} ${done}.`)
        return queryClient.invalidateQueries({ queryKey })
      },
      onError: (error: unknown) => {
        toast.error(
          readServiceError(error, `Gagal ${failed} ${noun.toLowerCase()}.`),
        )
      },
    })
  }

  return {
    create: useStep(api.create, 'disimpan', 'menyimpan'),
    update: useStep(
      ({ id, body }: { id: string; body: Body & VersionBody }) =>
        api.update(id, body),
      'diperbarui',
      'menyimpan',
    ),
    publish: useStep(
      ({ id, version }: PublishableItem) => api.publish(id, { version }),
      'diterbitkan',
      'menerbitkan',
    ),
    unpublish: useStep(
      ({ id, version }: PublishableItem) => api.unpublish(id, { version }),
      'dikembalikan ke draf',
      'menarik',
    ),
    archive: useStep(
      ({ id, version }: PublishableItem) => api.archive(id, { version }),
      'diarsipkan',
      'mengarsipkan',
    ),
    restore: useStep(
      ({ id }: PublishableItem) => api.restore(id),
      'dipulihkan',
      'memulihkan',
    ),
    remove: useStep(
      ({ id }: PublishableItem) => api.remove(id),
      'dihapus',
      'menghapus',
    ),
  }
}
