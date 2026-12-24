import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { PlusIcon, ShieldIcon, UsersIcon } from '@/components/Icons';
import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Input,
    LinkButton,
    PageHeader,
    Pagination,
    SortableTh,
} from '@/components/ui';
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
    filters,
}: {
    roles: Paginator<RoleRow>;
    total_permissions: number;
    filters: { search: string; sort: string; dir: string };
}) {
    const { t } = useT();
    const [search, setSearch] = useState(filters.search ?? '');

    const navigate = (overrides: Record<string, string | undefined> = {}) => {
        const params: Record<string, string> = {};
        const nextSearch = overrides.search ?? search;
        const nextSort = overrides.sort ?? filters.sort;
        const nextDir = overrides.dir ?? filters.dir;
        if (nextSearch) params.search = nextSearch;
        if (nextSort) params.sort = nextSort;
        if (nextDir) params.dir = nextDir;
        router.get('/roles', params, { preserveState: true, preserveScroll: true, replace: true });
    };

    const apply = (e: React.FormEvent) => {
        e.preventDefault();
        navigate();
    };

    const handleSort = (column: string) => {
        const nextDir = filters.sort === column && filters.dir === 'asc' ? 'desc' : 'asc';
        navigate({ sort: column, dir: nextDir });
    };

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
                            <UsersIcon className="h-4 w-4" />
                            {t('Users')}
                        </LinkButton>
                        <LinkButton href="/roles/create">
                            <PlusIcon className="h-4 w-4" />
                            {t('New role')}
                        </LinkButton>
                    </div>
                }
            />

            <Card className="mb-5 p-4">
                <form onSubmit={apply} className="flex gap-2">
                    <Input
                        placeholder={t('Search')}
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <Button type="submit">{t('Filter')}</Button>
                    <Button
                        type="button"
                        variant="secondary"
                        onClick={() => {
                            setSearch('');
                            router.get('/roles');
                        }}
                    >
                        {t('Clear')}
                    </Button>
                </form>
            </Card>

            <Card className="overflow-hidden">
                {roles.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-100 bg-slate-50/70 text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:border-slate-800 dark:bg-slate-800/30 dark:text-slate-400">
                                <tr>
                                    <SortableTh
                                        label={t('Name')}
                                        column="name"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Guard')}
                                        column="guard_name"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <th className="px-5 py-3.5 text-start">{t('Permissions')}</th>
                                    <th className="px-5 py-3.5 text-start">{t('Users')}</th>
                                    <th className="px-5 py-3.5 text-end">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800/70">
                                {roles.data.map((role) => {
                                    const pct =
                                        total_permissions > 0
                                            ? Math.round((role.permissions_count / total_permissions) * 100)
                                            : 0;
                                    return (
                                        <tr
                                            key={role.id}
                                            className="transition-colors hover:bg-slate-50/80 dark:hover:bg-slate-800/40"
                                        >
                                            <td className="px-5 py-4">
                                                <div className="flex items-center gap-3">
                                                    <div
                                                        className={`flex h-9 w-9 shrink-0 items-center justify-center rounded-xl ${
                                                            role.is_super_admin
                                                                ? 'bg-amber-50 text-amber-600 dark:bg-amber-950/60 dark:text-amber-400'
                                                                : 'bg-teal-50 text-teal-700 dark:bg-teal-950/60 dark:text-teal-300'
                                                        }`}
                                                    >
                                                        <ShieldIcon className="h-4.5 w-4.5" />
                                                    </div>
                                                    <div className="flex flex-wrap items-center gap-2">
                                                        <Link
                                                            href={`/roles/${role.id}/edit`}
                                                            className="font-semibold text-slate-900 hover:text-teal-700 dark:text-white dark:hover:text-teal-400"
                                                        >
                                                            {role.name}
                                                        </Link>
                                                        {role.is_super_admin && (
                                                            <span className="rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-700 ring-1 ring-inset ring-amber-200/80 dark:bg-amber-950/60 dark:text-amber-300 dark:ring-amber-800/60">
                                                                {t('Protected')}
                                                            </span>
                                                        )}
                                                    </div>
                                                </div>
                                            </td>
                                            <td className="px-5 py-4">
                                                <span className="rounded-lg bg-slate-100 px-2.5 py-1 font-mono text-xs text-slate-600 dark:bg-slate-800 dark:text-slate-300">
                                                    {role.guard_name}
                                                </span>
                                            </td>
                                            <td className="px-5 py-4">
                                                <div className="flex items-center gap-3">
                                                    <div className="h-1.5 w-24 overflow-hidden rounded-full bg-slate-100 dark:bg-slate-800">
                                                        <div
                                                            className="h-full rounded-full bg-teal-600 transition-all dark:bg-teal-500"
                                                            style={{ width: `${pct}%` }}
                                                        />
                                                    </div>
                                                    <span className="text-xs font-semibold text-slate-700 tabular-nums dark:text-slate-300">
                                                        {role.permissions_count} / {total_permissions}
                                                    </span>
                                                </div>
                                            </td>
                                            <td className="px-5 py-4">
                                                <span className="inline-flex items-center gap-1.5 text-slate-600 tabular-nums dark:text-slate-400">
                                                    <UsersIcon className="h-3.5 w-3.5 text-slate-400" />
                                                    {role.users_count}
                                                </span>
                                            </td>
                                            <td className="px-5 py-4 text-end">
                                                <div className="inline-flex items-center gap-3">
                                                    <Link
                                                        href={`/roles/${role.id}/edit`}
                                                        className="text-xs font-semibold text-teal-700 hover:underline dark:text-teal-400"
                                                    >
                                                        {t('Edit')}
                                                    </Link>
                                                    {!role.is_super_admin && (
                                                        <button
                                                            type="button"
                                                            onClick={() => destroy(role)}
                                                            className="cursor-pointer text-xs font-semibold text-rose-600 hover:underline dark:text-rose-400"
                                                        >
                                                            {t('Delete')}
                                                        </button>
                                                    )}
                                                </div>
                                            </td>
                                        </tr>
                                    );
                                })}
                            </tbody>
                        </table>
                    </div>
                )}
                <Pagination paginator={roles} />
            </Card>
        </AppShell>
    );
}
