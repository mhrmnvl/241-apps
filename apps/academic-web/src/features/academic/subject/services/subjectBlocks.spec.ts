import { describe, expect, it } from 'vitest'
import type { Subject, SubjectGroup } from '../types'
import {
  buildSubjectBlocks,
  filterSubjectBlocks,
  moveSubjectRow,
  toSubjectOrder,
  toSubjectRows,
} from './subjectBlocks'

const subject = (id: string, sortOrder: number, groupId: string | null) =>
  ({ id, name: `Mapel ${id}`, code: id, sortOrder, groupId }) as Subject

const PAI: SubjectGroup = { id: 'pai', name: 'Agama Islam', sortOrder: 1 }
const BOARDING: SubjectGroup = { id: 'pes', name: 'Pesantren', sortOrder: 3 }
const blocks = buildSubjectBlocks(
  [BOARDING, PAI],
  [
    subject('nahwu', 2, 'pes'),
    subject('fikih', 2, 'pai'),
    subject('mtk', 2, null),
    subject('balaghoh', 1, 'pes'),
    subject('quran', 1, 'pai'),
  ],
)

const keys = (list: typeof blocks) => toSubjectRows(list).map((row) => row.key)

describe('subjectBlocks', () => {
  it('puts subjects under their group in one order', () => {
    expect(keys(blocks)).toEqual([
      'pai',
      'quran',
      'fikih',
      'mtk',
      'pes',
      'balaghoh',
      'nahwu',
    ])
  })

  it('keeps a subject visible when its group is not in the list', () => {
    const lost = buildSubjectBlocks([], [subject('fikih', 1, 'gone')])
    expect(toSubjectOrder(lost).blocks).toEqual([
      { groupId: null, subjectIds: ['fikih'] },
    ])
  })

  it('moves a group with its subjects', () => {
    expect(keys(moveSubjectRow(blocks, 'pes', -1))).toEqual([
      'pai',
      'quran',
      'fikih',
      'pes',
      'balaghoh',
      'nahwu',
      'mtk',
    ])
  })

  it('moves a subject only inside its group', () => {
    const moved = moveSubjectRow(blocks, 'fikih', -1)
    expect(toSubjectOrder(moved).blocks[0]).toEqual({
      groupId: 'pai',
      subjectIds: ['fikih', 'quran'],
    })
    expect(keys(moveSubjectRow(blocks, 'fikih', 1))).toEqual(keys(blocks))
  })

  it('marks the first and last place a row can take', () => {
    const edges = toSubjectRows(blocks)
      .filter((row) => row.isFirst || row.isLast)
      .map((row) => [row.key, row.isFirst, row.isLast])
    expect(edges).toEqual([
      ['pai', true, false],
      ['quran', true, false],
      ['fikih', false, true],
      ['pes', false, true],
      ['balaghoh', true, false],
      ['nahwu', false, true],
    ])
  })

  it('finds by name, code and group, and keeps the group above a match', () => {
    expect(keys(filterSubjectBlocks(blocks, ' NAHWU '))).toEqual([
      'pes',
      'nahwu',
    ])
    expect(keys(filterSubjectBlocks(blocks, 'agama'))).toEqual([
      'pai',
      'quran',
      'fikih',
    ])
    expect(keys(filterSubjectBlocks(blocks, 'xyz'))).toEqual([])
  })
})
