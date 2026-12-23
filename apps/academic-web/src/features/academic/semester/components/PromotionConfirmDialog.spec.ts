// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import PromotionConfirmDialog from './PromotionConfirmDialog.vue'

const fullClass = {
  classroomId: 'c1',
  classroomName: 'VII-A',
  capacity: 32,
  enrolled: 30,
  incoming: 5,
  missingSeats: 3,
}

function render(fullClasses: (typeof fullClass)[]) {
  return mount(PromotionConfirmDialog, {
    props: {
      open: true,
      isPreviewing: false,
      isPromoting: false,
      previewRows: [],
      promotionPreview: {
        fullClasses,
        items: [],
        promotedCount: 5,
        repeatedCount: 0,
        totalStudents: 5,
      },
      summaryStats: { approved: 5, declined: 0, total: 5 },
    },
    global: {
      stubs: {
        Dialog: { template: '<div><slot /></div>' },
        DialogContent: { template: '<div><slot /></div>' },
        DialogHeader: { template: '<div><slot /></div>' },
        DialogTitle: { template: '<div><slot /></div>' },
        DialogDescription: { template: '<div><slot /></div>' },
        DialogBody: { template: '<div><slot /></div>' },
        DialogFooter: { template: '<div><slot /></div>' },
      },
    },
  })
}

function confirmButton(wrapper: ReturnType<typeof render>) {
  const button = wrapper
    .findAll('button')
    .find((item) => item.text().includes('Ya, Proses Sekarang'))
  if (!button) throw new Error('Confirm button not found')
  return button
}

describe('PromotionConfirmDialog', () => {
  it('names the full classes and blocks the promotion', () => {
    const wrapper = render([fullClass])

    expect(wrapper.text()).toContain('Kapasitas kelas tidak cukup')
    expect(wrapper.text()).toContain(
      'VII-A: kapasitas 32, terisi 30, masuk 5, kurang 3 kursi',
    )
    expect(confirmButton(wrapper).attributes('disabled')).toBeDefined()
  })

  it('lets the promotion run when every class has room', async () => {
    const wrapper = render([])

    expect(wrapper.text()).not.toContain('Kapasitas kelas tidak cukup')
    await confirmButton(wrapper).trigger('click')
    expect(wrapper.emitted('execute')).toHaveLength(1)
  })
})
