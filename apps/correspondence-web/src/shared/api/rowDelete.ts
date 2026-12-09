export interface RowDeleteContext {
  closeAlert: () => void
  setLoading: (v: boolean) => void
}

export async function runRowDelete(
  action: () => Promise<void>,
  ctx: RowDeleteContext,
): Promise<void> {
  ctx.setLoading(true)
  try {
    await action()
    ctx.setLoading(false)
    ctx.closeAlert()
  } catch {
    ctx.setLoading(false)
  }
}
