import { Head } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { RoleForm } from '@/components/RoleForm';
import { LinkButton, PageHeader } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { PermissionGroup } from '@/lib/types';

export default function RolesCreate({
    groups,
    default_guard,
}: {
    groups: PermissionGroup[];
    default_guard: string;
}) {
    const { t } = useT();

    return (
        <AppShell>
            <Head title={t('Create role')} />
            <PageHeader
                title={t('Create role')}
                actions={
                    <LinkButton href="/roles" variant="secondary">
                        {t('Back')}
                    </LinkButton>
                }
            />
            <RoleForm
                groups={groups}
                initialGuard={default_guard}
                submitUrl="/roles"
                method="post"
            />
        </AppShell>
    );
}
