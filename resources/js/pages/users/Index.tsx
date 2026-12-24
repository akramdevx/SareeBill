import { Head, Link, router } from '@inertiajs/react';

import { PlusIcon, ShieldIcon } from '@/components/Icons';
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

function initialsOf(name: string): string {
    return name
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('') || 'U';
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
                            <ShieldIcon className="h-4 w-4" />
                            {t('Roles')}
                        </LinkButton>
                        <LinkButton href="/users/create">
                            <PlusIcon className="h-4 w-4" />
                            {t('New user')}
                        </LinkButton>
                    </div>
                }
            />

            <Card className="overflow-hidden">
                {users.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-100 bg-slate-50/70 text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:border-slate-800 dark:bg-slate-800/30 dark:text-slate-400">
                                <tr>
                                    <th className="px-5 py-3.5 text-start">{t('Name')}</th>
                                    <th className="px-5 py-3.5 text-start">{t('Email')}</th>
                                    <th className="px-5 py-3.5 text-start">{t('Roles')}</th>
                                    <th className="px-5 py-3.5 text-end">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800/70">
                                {users.data.map((user) => (
                                    <tr
                                        key={user.id}
                                        className="transition-colors hover:bg-slate-50/80 dark:hover:bg-slate-800/40"
                                    >
                                        <td className="px-5 py-4">
                                            <div className="flex items-center gap-3">
                                                <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-teal-50 text-xs font-bold text-teal-800 dark:bg-teal-950/60 dark:text-teal-300">
                                                    {initialsOf(user.name)}
                                                </div>
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <span className="font-semibold text-slate-900 dark:text-white">
                                                        {user.name}
                                                    </span>
                                                    {user.is_owner && (
                                                        <span className="rounded-full bg-teal-50 px-2 py-0.5 text-[11px] font-medium text-teal-700 ring-1 ring-inset ring-teal-200/80 dark:bg-teal-950/60 dark:text-teal-300 dark:ring-teal-800/60">
                                                            {t('Owner')}
                                                        </span>
                                                    )}
                                                </div>
                                            </div>
                                        </td>
                                        <td className="px-5 py-4 text-slate-600 dark:text-slate-400">
                                            {user.email}
                                        </td>
                                        <td className="px-5 py-4">
                                            <div className="flex flex-wrap gap-1.5">
                                                {user.roles.map((role) => (
                                                    <span
                                                        key={role.id}
                                                        className="inline-flex items-center gap-1 rounded-lg bg-slate-100 px-2.5 py-0.5 text-xs font-medium text-slate-700 dark:bg-slate-800 dark:text-slate-300"
                                                    >
                                                        <ShieldIcon className="h-3 w-3 text-teal-600 dark:text-teal-400" />
                                                        {role.name}
                                                    </span>
                                                ))}
                                                {user.roles.length === 0 && (
                                                    <span className="text-xs text-slate-400">—</span>
                                                )}
                                            </div>
                                        </td>
                                        <td className="px-5 py-4 text-end">
                                            <div className="inline-flex items-center gap-3">
                                                <Link
                                                    href={`/users/${user.id}/edit`}
                                                    className="text-xs font-semibold text-teal-700 hover:underline dark:text-teal-400"
                                                >
                                                    {t('Edit')}
                                                </Link>
                                                {!user.is_owner && (
                                                    <button
                                                        type="button"
                                                        onClick={() => destroy(user)}
                                                        className="cursor-pointer text-xs font-semibold text-rose-600 hover:underline dark:text-rose-400"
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
