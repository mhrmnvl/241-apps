export type Shape = 'rectangle' | 'triangle' | 'circle'

export function shapeFacts(shape: Shape, width: number, height: number) {
  if (shape === 'circle') {
    return { area: Math.PI * (width / 2) ** 2, edge: Math.PI * width }
  }
  if (shape === 'triangle') {
    return {
      area: (width * height) / 2,
      edge: width + 2 * Math.hypot(width / 2, height),
    }
  }
  return { area: width * height, edge: 2 * (width + height) }
}
