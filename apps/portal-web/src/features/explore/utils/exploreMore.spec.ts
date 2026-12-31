import { describe, expect, it } from 'vitest'
import { createMaze, stepInMaze, type Direction } from './maze'
import { packTasks, unpackTasks } from './taskList'
import { typingResult } from './typingResult'

const DIRECTIONS: Direction[] = ['up', 'right', 'down', 'left']

function reachable(size: number, random: () => number): number {
  const maze = createMaze(size, random)
  const seen = new Set([0])
  const waiting = [0]
  while (waiting.length > 0) {
    const place = waiting.pop() ?? 0
    for (const direction of DIRECTIONS) {
      const next = stepInMaze(maze, place, direction)
      if (!seen.has(next)) {
        seen.add(next)
        waiting.push(next)
      }
    }
  }
  return seen.size
}

describe('maze', () => {
  it('has a way to every place', () => {
    for (const value of [0, 0.3, 0.6, 0.99]) {
      expect(reachable(7, () => value)).toBe(49)
    }
    expect(reachable(9, Math.random)).toBe(81)
  })

  it('stays in place at a wall and never leaves the edge', () => {
    const maze = createMaze(5, () => 0.5)
    expect(stepInMaze(maze, 0, 'up')).toBe(0)
    expect(stepInMaze(maze, 0, 'left')).toBe(0)
    expect(stepInMaze(maze, 4, 'right')).toBe(4)
    expect(stepInMaze(maze, 24, 'down')).toBe(24)
  })
})

describe('task list', () => {
  it('keeps commas, colons and other signs in a task', () => {
    const tasks = [
      { text: 'Fikih: hal. 12, 13', isDone: false },
      { text: '100% selesai', isDone: true },
    ]
    expect(unpackTasks(packTasks(tasks).join(',').split(','))).toEqual(tasks)
  })

  it('leaves out saved text it cannot read', () => {
    expect(unpackTasks(['0:%E0%A4%A', 'x', '', '1:ok'])).toEqual([
      { text: 'ok', isDone: true },
    ])
  })
})

describe('typingResult', () => {
  it('counts words of five letters and the right letters only', () => {
    expect(typingResult('buku baru', 'buku baru', 6000)).toEqual({
      wordsPerMinute: 18,
      accuracy: 100,
    })
    expect(typingResult('buku baru', 'buka bara', 6000)).toEqual({
      wordsPerMinute: 14,
      accuracy: 78,
    })
  })

  it('has no result without time or letters', () => {
    expect(typingResult('buku', '', 1000)).toEqual({
      wordsPerMinute: 0,
      accuracy: 0,
    })
    expect(typingResult('buku', 'buku', 0).wordsPerMinute).toBe(0)
  })
})
