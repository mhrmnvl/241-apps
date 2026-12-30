import { describe, expect, it } from 'vitest'
import { neededScore, readScores } from './gradeAverage'
import { computerMove, winnerOf, type Mark } from './threeInRow'

const X: Mark = 'player'
const O: Mark = 'computer'
const _ = null

describe('three in a row', () => {
  it('finds a finished row, column and diagonal', () => {
    expect(winnerOf([X, X, X, _, O, O, _, _, _])).toBe(X)
    expect(winnerOf([O, X, _, O, X, _, O, _, X])).toBe(O)
    expect(winnerOf([X, O, _, O, X, _, _, _, X])).toBe(X)
    expect(winnerOf([X, O, X, X, O, O, O, X, X])).toBeNull()
  })

  it('wins when it can, blocks when it must and takes the middle', () => {
    expect(computerMove([X, X, _, O, O, _, _, _, _])).toBe(5)
    expect(computerMove([X, X, _, _, O, _, _, _, _])).toBe(2)
    expect(computerMove([X, _, _, _, _, _, _, _, _])).toBe(4)
  })

  it('always picks a free place and has none left on a full board', () => {
    expect(computerMove([_, X, _, X, O, X, _, X, _])).toBe(0)
    expect(computerMove([X, O, X, X, O, O, O, X, X])).toBe(-1)
  })
})

describe('gradeAverage', () => {
  it('reads scores between 0 and 100 and leaves out the rest', () => {
    expect(readScores('80, 75  90;100')).toEqual([80, 75, 90, 100])
    expect(readScores('0 101 -5 abc 7a')).toEqual([0])
    expect(readScores('')).toEqual([])
  })

  it('rounds the needed score up, so the target is really reached', () => {
    expect(neededScore([80, 75, 90], 85)).toBe(95)
    expect(neededScore([80, 81], 80.4)).toBe(81)
    expect(neededScore([], 75)).toBe(75)
    expect(neededScore([50, 50, 50], 85)).toBe(190)
    expect(neededScore([100, 100, 100], 70)).toBe(-20)
  })
})
