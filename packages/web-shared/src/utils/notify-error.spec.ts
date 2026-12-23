import { toast } from 'vue-sonner'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { notifyError } from './notify-error'
import { resetOutageNotifications } from './notify-outage'

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))

const toastError = vi.mocked(toast.error)
const refusal = 'Kelas VII-A sudah dikunci.'
const outage = { code: 'ERR_NETWORK' }
const badRequest = {
  response: { status: 400, data: { message: refusal } },
}

describe('notifyError', () => {
  beforeEach(() => {
    toastError.mockClear()
    resetOutageNotifications()
  })

  it('shows one titled toast for an outage and no second toast', () => {
    notifyError(outage, 'Gagal memuat data.')

    expect(toastError).toHaveBeenCalledTimes(1)
    expect(toastError).toHaveBeenCalledWith(
      'Layanan sedang tidak tersedia',
      expect.objectContaining({ id: expect.any(String) }),
    )
  })

  it('shows one toast with the sentence of the service for a 400', () => {
    notifyError(badRequest, 'Gagal memuat data.')

    expect(toastError).toHaveBeenCalledTimes(1)
    expect(toastError).toHaveBeenCalledWith(refusal, { id: refusal })
  })

  it('gives identical errors the same toast id', () => {
    notifyError(badRequest, 'Gagal memuat data.')
    notifyError(badRequest, 'Gagal memuat data.')

    expect(toastError.mock.calls[0][1]).toEqual(toastError.mock.calls[1][1])
  })
})
