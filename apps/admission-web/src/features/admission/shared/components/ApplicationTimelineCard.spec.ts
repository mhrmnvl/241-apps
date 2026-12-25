// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ApplicationTimelineCard from './ApplicationTimelineCard.vue'
import type { TimelineApplication } from '../timeline'

function makeApp(
  overrides: Partial<TimelineApplication> = {},
): TimelineApplication {
  return {
    status: 'DRAFT',
    createdAt: '2026-10-01T08:00:00Z',
    submittedAt: null,
    verifiedAt: null,
    decidedAt: null,
    enrolledAt: null,
    revisionNote: null,
    decisionNote: null,
    nis: null,
    ...overrides,
  }
}

describe('ApplicationTimelineCard', () => {
  it('renders 5 milestones for draft applications', () => {
    const wrapper = mount(ApplicationTimelineCard, {
      props: { application: makeApp() },
    })
    expect(wrapper.findAll('[data-test="timeline-event"]')).toHaveLength(5)
    expect(wrapper.text()).toContain('Akun & Formulir Dibuat')
    expect(wrapper.text()).toContain('Pengiriman Formulir')
    wrapper.unmount()
  })

  it('displays revision note alert when status is REVISION_NEEDED', () => {
    const wrapper = mount(ApplicationTimelineCard, {
      props: {
        application: makeApp({
          status: 'REVISION_NEEDED',
          submittedAt: '2026-10-02T08:00:00Z',
          revisionNote: 'Unggah ulang Kartu Keluarga yang jelas.',
        }),
      },
    })
    expect(wrapper.text()).toContain('Perlu Perbaikan Berkas')
    expect(wrapper.text()).toContain(
      'Catatan: Unggah ulang Kartu Keluarga yang jelas.',
    )
    wrapper.unmount()
  })

  it('omits enrollment milestone for rejected applications and shows decision note', () => {
    const wrapper = mount(ApplicationTimelineCard, {
      props: {
        application: makeApp({
          status: 'REJECTED',
          submittedAt: '2026-10-02T08:00:00Z',
          decidedAt: '2026-10-10T08:00:00Z',
          decisionNote: 'Kuota gelombang sudah terpenuhi.',
        }),
      },
    })
    expect(wrapper.findAll('[data-test="timeline-event"]')).toHaveLength(4)
    expect(wrapper.text()).toContain('Keputusan: Ditolak')
    expect(wrapper.text()).toContain('Kuota gelombang sudah terpenuhi.')
    wrapper.unmount()
  })

  it('shows NIS when applicant is ENROLLED', () => {
    const wrapper = mount(ApplicationTimelineCard, {
      props: {
        application: makeApp({
          status: 'ENROLLED',
          submittedAt: '2026-10-02T08:00:00Z',
          verifiedAt: '2026-10-05T08:00:00Z',
          decidedAt: '2026-10-10T08:00:00Z',
          enrolledAt: '2026-10-15T08:00:00Z',
          nis: '262707001',
        }),
      },
    })
    expect(wrapper.text()).toContain('Daftar Ulang Selesai')
    expect(wrapper.text()).toContain('NIS 262707001')
    wrapper.unmount()
  })

  it('names who verified and decided, only when known', () => {
    const wrapper = mount(ApplicationTimelineCard, {
      props: {
        application: makeApp({
          status: 'ACCEPTED',
          verifiedByName: 'Dedi',
          decidedByName: 'Siti',
        }),
      },
    })
    const events = wrapper.findAll('[data-test="timeline-event"]')
    expect(events[2]!.text()).toContain('Oleh Dedi')
    expect(events[3]!.text()).toContain('Oleh Siti')
    expect(events[4]!.text()).not.toContain('Oleh')
    wrapper.unmount()
  })
})
