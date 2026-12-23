import { describe, expect, it, vi } from 'vitest'
import { confirmedDelete } from './tableColumn'

function callbacks() {
  return { closeAlert: vi.fn(), setLoading: vi.fn() }
}

describe('confirmedDelete', () => {
  it('shows progress and closes the dialog once the delete is done', async () => {
    const dialog = callbacks()
    const order: string[] = []
    dialog.setLoading.mockImplementation((state) => order.push(`load ${state}`))
    dialog.closeAlert.mockImplementation(() => order.push('close'))
    await confirmedDelete(() => {
      order.push('delete')
      return Promise.resolve()
    })(dialog)
    expect(order).toEqual(['load true', 'delete', 'load false', 'close'])
  })

  it('keeps the dialog open and usable when the delete fails', async () => {
    const dialog = callbacks()
    await confirmedDelete(() => Promise.reject(new Error('in use')))(dialog)
    expect(dialog.closeAlert).not.toHaveBeenCalled()
    expect(dialog.setLoading).toHaveBeenLastCalledWith(false)
  })
})
