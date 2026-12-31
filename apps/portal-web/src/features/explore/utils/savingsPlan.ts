export function weeksToGoal(
  goal: number,
  saved: number,
  weekly: number,
): number | null {
  if (saved >= goal) return 0
  return weekly > 0 ? Math.ceil((goal - saved) / weekly) : null
}
