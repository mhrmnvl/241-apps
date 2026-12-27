import { finesApi } from '../api/finesApi'
import type {
  CollectedFinesQuery,
  ListFinesQuery,
  WaiveFineInput,
} from '../types'

export const finesService = {
  list: (query?: ListFinesQuery) => finesApi.list(query),
  collected: (query: CollectedFinesQuery) => finesApi.collected(query),
  pay: (id: string) => finesApi.pay(id),
  waive: (id: string, payload: WaiveFineInput) => finesApi.waive(id, payload),
}
