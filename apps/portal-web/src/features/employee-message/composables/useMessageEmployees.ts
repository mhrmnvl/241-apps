import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { employeeMessageApi } from '../api/employeeMessageApi'
import { MESSAGE_EMPLOYEES_KEY } from '../employeeMessageFeature'

export function useMessageEmployees() {
  const query = useQuery({
    queryKey: MESSAGE_EMPLOYEES_KEY,
    queryFn: () => employeeMessageApi.listEmployees(),
  })
  const options = computed(() =>
    (query.data.value ?? []).map(({ id, name, position }) => ({
      value: id,
      label: position ? `${name}, ${position}` : name,
    })),
  )
  return { query, options }
}
