import { toast } from 'vue-sonner'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { notifyError } from './notify-error'
import { resetOutageNotifications } from './notify-outage'

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))

const toastError = vi.mocked(toast.error)
const outage = { code: 'ERR_NETWORK' }
const badRequest = {
  response: { status: 400, data: { message: 'invalid credentials' } },
}
const mapped = 'Email atau kata sandi yang Anda masukkan salah.'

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

  it('shows one toast with the mapped message for a 400 error', () => {
    notifyError(badRequest, 'Gagal memuat data.')

    expect(toastError).toHaveBeenCalledTimes(1)
    expect(toastError).toHaveBeenCalledWith(mapped, { id: mapped })
  })

  it('gives identical errors the same toast id', () => {
    notifyError(badRequest, 'Gagal memuat data.')
    notifyError(badRequest, 'Gagal memuat data.')

    expect(toastError.mock.calls[0][1]).toEqual(toastError.mock.calls[1][1])
  })
})
