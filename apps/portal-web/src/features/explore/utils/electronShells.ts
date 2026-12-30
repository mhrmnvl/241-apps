const SHELL_SIZES = [2, 8, 8, 2]

export function electronShells(atomicNumber: number): number[] {
  let left = atomicNumber
  return SHELL_SIZES.map((size) => {
    const filled = Math.min(size, left)
    left -= filled
    return filled
  }).filter((filled) => filled > 0)
}
