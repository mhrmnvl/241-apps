// @vitest-environment happy-dom
import { mount, RouterLinkStub } from '@vue/test-utils'
import { expect, it } from 'vitest'
import type { SchoolIdentitySnapshot } from '../types'
import LandingFooter from './LandingFooter.vue'

const rowsFor = (identity: Partial<SchoolIdentitySnapshot>) =>
  mount(LandingFooter, {
    props: { identity: identity as SchoolIdentitySnapshot },
    global: { stubs: { RouterLink: RouterLinkStub } },
  })
    .findAll('.footer-details div')
    .map((row) => [
      row.get('dt').text(),
      row.get('dd').text(),
      row.find('a').exists() ? row.get('a').attributes('href') : null,
    ])

it('breaks the name of the school only between its two parts', () => {
  const wrapper = mount(LandingFooter, {
    props: {
      identity: {
        name: 'Madrasah Tsanawiyah Persis 241 Al-Ikhlash',
      },
    },
    global: { stubs: { RouterLink: RouterLinkStub } },
  })
  expect(wrapper.get('.footer-brand-name').element.textContent?.trim()).toBe(
    'Madrasah\u00a0Tsanawiyah Persis\u00a0241\u00a0Al-\u2060Ikhlash',
  )
})

it('gives every known fact a line of its own and leaves out the rest', () => {
  expect(
    rowsFor({ nsm: '123', phone: '0221234', email: 'contoh@example.com' }),
  ).toEqual([
    ['NSM', '123', null],
    ['Telepon', '0221234', 'tel:0221234'],
    ['Surel', 'contoh@example.com', 'mailto:contoh@example.com'],
  ])
  expect(rowsFor({})).toEqual([])
})
