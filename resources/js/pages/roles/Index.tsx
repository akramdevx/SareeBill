import { Head, Link, router } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { Card, EmptyState, LinkButton, PageHeader, Pagination } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Paginator } from '@/lib/types';

interface RoleRow {
    id: number;
    name: string;
    guard_name: string;
    is_super_admin: boolean;
    permissions_count: number;
    users_count: number;
    updated_at: string | null;
}

export default function RolesIndex({
    roles,
    total_permissions,
}: {
    roles: Paginator<RoleRow>;
    total_permissions: number;
}) {
    const { t } = useT();

    const destroy = (role: RoleRow) => {
        if (!window.confirm(t('Are you sure you want to delete this role?'))) return;
        router.delete(`/roles/${role.id}`);
    };

    return (
        <AppShell>
            <Head title={t('Roles & Permissions')} />
            <PageHeader
                title={t('Roles & Permissions')}
                actions={
                    <div className="flex items-center gap-2">
                        <LinkButton href="/users" variant="secondary">
                            {t('Users')}
                        </LinkButton>
                        <LinkButton href="/roles/create">+ {t('New role')}</LinkButton>
                    </div>
                }
            />

            <Card>
                {roles.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                <tr>
                                    <th className="px-4 py-3 text-start font-medium">{t('Name')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Guard')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Permissions')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Users')}</th>
                                    <th className="px-4 py-3 text-end font-medium">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {roles.data.map((role) => (
                                    <tr key={role.id}>
                                        <td className="px-4 py-3 font-medium">
                                            <Link
                                                href={`/roles/${role.id}/edit`}
                                                className="text-slate-900 hover:text-teal-700 dark:text-white dark:hover:text-teal-400"
                                            >
                                                {role.name}
                                            </Link>
                                            {role.is_super_admin && (
                                                <span className="ms-2 rounded-full bg-amber-100 px-2 py-0.5 text-xs font-medium text-amber-800 dark:bg-amber-950 dark:text-amber-300">
                                                    {t('Protected')}
                                                </span>
                                            )}
                                        </td>
                                        <td className="px-4 py-3">
                                            <span className="rounded-md bg-slate-100 px-2 py-0.5 font-mono text-xs text-slate-700 dark:bg-slate-800 dark:text-slate-300">
                                                {role.guard_name}
                                            </span>
                                        </td>
                                        <td className="px-4 py-3">
                                            <span className="rounded-full bg-teal-50 px-2.5 py-0.5 text-xs font-semibold text-teal-700 dark:bg-teal-950/60 dark:text-teal-300">
                                                {role.permissions_count} / {total_permissions}
                                            </span>
                                        </td>
                                        <td className="px-4 py-3 text-slate-600 dark:text-slate-400">
                                            {role.users_count}
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            <div className="inline-flex items-center gap-3">
                                                <Link
                                                    href={`/roles/${role.id}/edit`}
                                                    className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                                >
                                                    {t('Edit')}
                                                </Link>
                                                {!role.is_super_admin && (
                                                    <button
                                                        type="button"
                                                        onClick={() => destroy(role)}
                                                        className="text-xs font-medium text-rose-600 hover:underline dark:text-rose-400"
                                                    >
                                                        {t('Delete')}
                                                    </button>
                                                )}
                                            </div>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
                <Pagination paginator={roles} />
            </Card>
        </AppShell>
    );
}
