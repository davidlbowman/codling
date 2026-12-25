import type { ComponentType } from 'react'
import { useTenant } from '../tenants/useTenant'
import { Spinner } from '../ui/Spinner'

type TenantProps = { tenantId: string }

export function withTenant<P extends TenantProps>(Inner: ComponentType<P>) {
  function WithTenant(props: Omit<P, 'tenantId'>) {
    const tenant = useTenant()
    if (!tenant) return <Spinner />
    return <Inner {...(props as P)} tenantId={tenant.id} />
  }
  WithTenant.displayName = `withTenant(${Inner.displayName ?? Inner.name})`
  return WithTenant
}

function Usage({ tenantId }: TenantProps) {
  return <p>Usage for {tenantId}</p>
}

export const TenantUsage = withTenant(Usage)
