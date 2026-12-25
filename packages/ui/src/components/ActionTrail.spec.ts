// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ActionTrail from './ActionTrail.vue'

describe('ActionTrail', () => {
  it('names who did what and leaves out what has not happened', () => {
    const wrapper = mount(ActionTrail, {
      props: {
        actions: [
          ['Dibuat', 'Dedi', '2026-12-25T07:30:00Z'],
          ['Disetujui', null, null],
          ['Dibatalkan', null, '2026-12-25T08:00:00Z'],
        ],
      },
    })
    expect(wrapper.text()).toBe(
      'Dibuat oleh Dedi, 25 Des 2026, 14.30 · Dibatalkan 25 Des 2026, 15.00',
    )
  })

  it('shows nothing when nothing happened', () => {
    const wrapper = mount(ActionTrail, { props: { actions: [['Disetujui']] } })
    expect(wrapper.find('p').exists()).toBe(false)
  })
})
