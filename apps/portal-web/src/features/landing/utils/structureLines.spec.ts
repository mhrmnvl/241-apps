import { describe, expect, it } from 'vitest'
import { structureLines } from './structureLines'

const pathOf = (above: number, below: number) =>
  decodeURIComponent(structureLines(above, below))

describe('structureLines', () => {
  it('starts below every role above and ends at every role below', () => {
    const path = pathOf(1, 4)
    expect(path.match(/M\d+ 0 /g)).toEqual(['M300 0 '])
    expect(path.match(/M\d+ 27 L/g)).toEqual([
      'M75 27 L',
      'M225 27 L',
      'M375 27 L',
      'M525 27 L',
    ])
  })

  it('reaches a role above that stands wider than the row below', () => {
    expect(pathOf(4, 1)).toContain('M75 27 C')
    expect(pathOf(4, 1)).toContain('525 27')
  })
})
