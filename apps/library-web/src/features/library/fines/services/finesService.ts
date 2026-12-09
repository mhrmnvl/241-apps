import { finesApi } from '../api/finesApi'
import type { ListFinesQuery, WaiveFineInput } from '../types'

export const finesService = {
  list: (query?: ListFinesQuery) => finesApi.list(query),
  pay: (id: string) => finesApi.pay(id),
  waive: (id: string, payload: WaiveFineInput) => finesApi.waive(id, payload),
}
