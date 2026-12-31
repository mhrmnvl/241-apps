// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import type { SchoolLeadershipMember } from '../types'
import LandingIdentityColumn from './LandingIdentityColumn.vue'

const rowsFor = (leadership: SchoolLeadershipMember[]) =>
  mount(LandingIdentityColumn, { props: { leadership } })
    .findAll('.identity-row')
    .map((row) => [row.get('dt').text(), row.get('dd').text()])

it('names the head of the school and nobody else', () => {
  const deputy = {
    userId: 'u1',
    name: 'Contoh Wakil',
    positionName: 'Wakamad Kurikulum',
  }
  const head = {
    userId: 'u2',
    name: 'Contoh Kepala',
    positionName: 'Kepala Madrasah',
  }
  expect(rowsFor([deputy, head])).toContainEqual([
    'Kepala Madrasah',
    'Contoh Kepala',
  ])
  expect(rowsFor([deputy]).map(([label]) => label)).toEqual(['Nama Satuan'])
})
