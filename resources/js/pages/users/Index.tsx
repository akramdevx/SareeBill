import { Head, Link, router } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { Card, EmptyState, LinkButton, PageHeader, Pagination } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Paginator, RoleItem } from '@/lib/types';

interface UserRow {
    id: number;
    name: string;
    email: string;
    is_owner: boolean;
    roles: RoleItem[];
}

export default function UsersIndex({ users }: { users: Paginator<UserRow> }) {
    const { t } = useT();

    const destroy = (user: UserRow) => {
        if (!window.confirm(t('Are you sure you want to delete this user?'))) return;
        router.delete(`/users/${user.id}`);
    };

    return (
        <AppShell>
            <Head title={t('Users')} />
            <PageHeader
                title={t('Users')}
                actions={
                    <div className="flex items-center gap-2">
                        <LinkButton href="/roles" variant="secondary">
                            {t('Roles')}
                        </LinkButton>
                        <LinkButton href="/users/create">+ {t('New user')}</LinkButton>
                    </div>
                }
            />

            <Card>
                {users.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                <tr>
                                    <th className="px-4 py-3 text-start font-medium">{t('Name')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Email')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Roles')}</th>
                                    <th className="px-4 py-3 text-end font-medium">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {users.data.map((user) => (
                                    <tr key={user.id}>
                                        <td className="px-4 py-3 font-medium">
                                            {user.name}{' '}
                                            {user.is_owner && (
                                                <span className="ms-1.5 rounded-full bg-teal-100 px-2 py-0.5 text-xs font-medium text-teal-800 dark:bg-teal-950 dark:text-teal-300">
                                                    {t('Owner')}
                                                </span>
                                            )}
                                        </td>
                                        <td className="px-4 py-3 text-slate-600 dark:text-slate-400">
                                            {user.email}
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="flex flex-wrap gap-1">
                                                {user.roles.map((role) => (
                                                    <span
                                                        key={role.id}
                                                        className="rounded-md bg-slate-100 px-2 py-0.5 text-xs text-slate-700 dark:bg-slate-800 dark:text-slate-300"
                                                    >
                                                        {role.name}
                                                    </span>
                                                ))}
                                            </div>
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            <div className="inline-flex items-center gap-3">
                                                <Link
                                                    href={`/users/${user.id}/edit`}
                                                    className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                                >
                                                    {t('Edit')}
                                                </Link>
                                                {!user.is_owner && (
                                                    <button
                                                        type="button"
                                                        onClick={() => destroy(user)}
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
                <Pagination paginator={users} />
            </Card>
        </AppShell>
    );
}
