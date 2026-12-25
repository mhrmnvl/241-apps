// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import DispositionPanel from './DispositionPanel.vue'

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const alertDialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template:
    '<div v-if="open" data-testid="delete-disposition-dialog"><slot /></div>',
})

const stubs = {
  AlertDialog: alertDialogStub,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
}

const sampleDispositions = [
  {
    id: 'disp-1',
    incomingLetterId: 'inc-1',
    assigneeUserId: 'user-2',
    assigneeNameSnapshot: 'Ahmad Fauzi, S.Pd.',
    assigneePositionSnapshot: 'Wakamad Kurikulum',
    instruction: 'Mohon hadiri rapat <script>alert(1)</script>',
    dueDate: '2026-12-10',
    status: 'PENDING' as const,
    completionNote: null,
    assignedById: 'user-1',
    updatedById: null,
    completedAt: null,
    createdAt: '2026-12-07T00:00:00.000Z',
    updatedAt: '2026-12-07T00:00:00.000Z',
  },
  {
    id: 'disp-2',
    incomingLetterId: 'inc-1',
    assigneeUserId: 'user-3',
    assigneeNameSnapshot: 'Siti Aminah, S.Pd.',
    assigneePositionSnapshot: null,
    instruction: 'Arsipkan laporan kegiatan.',
    dueDate: null,
    status: 'COMPLETED' as const,
    completionNote: 'Sudah dilaksanakan sesuai arahan.',
    assignedById: 'user-1',
    updatedById: 'user-1',
    completedAt: '2026-12-08T10:00:00.000Z',
    createdAt: '2026-12-07T00:00:00.000Z',
    updatedAt: '2026-12-08T10:00:00.000Z',
  },
]

describe('DispositionPanel', () => {
  it('renders empty state noting disposition is optional when there are no dispositions', () => {
    const wrapper = mount(DispositionPanel, {
      props: {
        dispositions: [],
        canManage: false,
      },
      global: { stubs },
    })

    expect(wrapper.text()).toContain('Belum ada disposisi')
    expect(wrapper.text()).toContain('opsional')
    expect(
      wrapper.find('[data-testid="add-disposition-button"]').exists(),
    ).toBe(false)
    wrapper.unmount()
  })

  it('displays dispositions with status badges and safe escaped text while gating manage actions', () => {
    const readOnlyWrapper = mount(DispositionPanel, {
      props: {
        dispositions: sampleDispositions,
        canManage: false,
      },
      global: { stubs },
    })

    const text = readOnlyWrapper.text()
    expect(text).toContain('Ahmad Fauzi, S.Pd.')
    expect(text).toContain('Wakamad Kurikulum')
    expect(text).toContain('Menunggu')
    expect(text).toContain('Siti Aminah, S.Pd.')
    expect(text).toContain('Selesai')
    expect(text).toContain('Sudah dilaksanakan sesuai arahan.')
    expect(text).toContain('<script>alert(1)</script>')
    expect(readOnlyWrapper.find('script').exists()).toBe(false)
    expect(
      readOnlyWrapper.find('[data-testid="add-disposition-button"]').exists(),
    ).toBe(false)
    expect(
      readOnlyWrapper
        .find('[data-testid="disposition-status-button-disp-1"]')
        .exists(),
    ).toBe(false)
    expect(
      readOnlyWrapper
        .find('[data-testid="disposition-edit-button-disp-1"]')
        .exists(),
    ).toBe(false)
    expect(
      readOnlyWrapper
        .find('[data-testid="disposition-delete-button-disp-1"]')
        .exists(),
    ).toBe(false)
    readOnlyWrapper.unmount()
  })

  it('renders add, update-status, edit, and delete controls when canManage is true', async () => {
    const wrapper = mount(DispositionPanel, {
      props: {
        dispositions: sampleDispositions,
        canManage: true,
      },
      global: { stubs },
    })

    await wrapper.get('[data-testid="add-disposition-button"]').trigger('click')
    expect(wrapper.emitted('add')).toHaveLength(1)

    await wrapper
      .get('[data-testid="disposition-status-button-disp-1"]')
      .trigger('click')
    expect(wrapper.emitted('update-status')?.[0]).toEqual([
      sampleDispositions[0],
    ])

    await wrapper
      .get('[data-testid="disposition-edit-button-disp-1"]')
      .trigger('click')
    expect(wrapper.emitted('edit')?.[0]).toEqual([sampleDispositions[0]])

    await wrapper
      .get('[data-testid="disposition-delete-button-disp-1"]')
      .trigger('click')
    await flushPromises()
    await wrapper
      .get('[data-testid="confirm-delete-disposition"]')
      .trigger('click')
    expect(wrapper.emitted('delete')?.[0]).toEqual([sampleDispositions[0]])
    wrapper.unmount()
  })
})
