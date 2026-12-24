import { Head } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { RoleForm } from '@/components/RoleForm';
import { LinkButton, PageHeader } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { PermissionGroup } from '@/lib/types';

interface RoleEditData {
    id: number;
    name: string;
    guard_name: string;
    is_super_admin: boolean;
    permission_ids: number[];
}

export default function RolesEdit({
    role,
    groups,
}: {
    role: RoleEditData;
    groups: PermissionGroup[];
}) {
    const { t } = useT();

    return (
        <AppShell>
            <Head title={`${t('Edit role')} — ${role.name}`} />
            <PageHeader
                title={role.name}
                actions={
                    <LinkButton href="/roles" variant="secondary">
                        {t('Back')}
                    </LinkButton>
                }
            />
            <RoleForm
                groups={groups}
                initialName={role.name}
                initialGuard={role.guard_name}
                initialPermissionIds={role.permission_ids}
                isSuperAdmin={role.is_super_admin}
                submitUrl={`/roles/${role.id}`}
                method="put"
            />
        </AppShell>
    );
}
