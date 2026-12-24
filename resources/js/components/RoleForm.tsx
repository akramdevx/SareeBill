import { useForm } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { Button, Card, Field, Input, LinkButton } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { PermissionGroup } from '@/lib/types';

interface RoleFormProps {
    groups: PermissionGroup[];
    initialName?: string;
    initialGuard?: string;
    initialPermissionIds?: number[];
    isSuperAdmin?: boolean;
    submitUrl: string;
    method: 'post' | 'put';
}

export function RoleForm({
    groups,
    initialName = '',
    initialGuard = 'web',
    initialPermissionIds = [],
    isSuperAdmin = false,
    submitUrl,
    method,
}: RoleFormProps) {
    const { t } = useT();
    const [activeTab, setActiveTab] = useState<'resource' | 'page'>('resource');
    const [search, setSearch] = useState('');

    const allPermissionIds = useMemo(
        () => groups.flatMap((group) => group.permissions.map((p) => p.id)),
        [groups],
    );

    const form = useForm({
        name: initialName,
        permissions: isSuperAdmin ? allPermissionIds : initialPermissionIds,
    });

    const selectedSet = useMemo(() => new Set(form.data.permissions), [form.data.permissions]);

    const resourceGroups = useMemo(
        () => groups.filter((group) => group.category === 'resource'),
        [groups],
    );
    const pageGroups = useMemo(
        () => groups.filter((group) => group.category === 'page'),
        [groups],
    );

    const resourceCount = useMemo(
        () => resourceGroups.reduce((sum, g) => sum + g.permissions.length, 0),
        [resourceGroups],
    );
    const pageCount = useMemo(
        () => pageGroups.reduce((sum, g) => sum + g.permissions.length, 0),
        [pageGroups],
    );

    const visibleGroups = useMemo(() => {
        const list = activeTab === 'resource' ? resourceGroups : pageGroups;
        const query = search.trim().toLowerCase();
        if (!query) return list;

        return list
            .map((group) => ({
                ...group,
                permissions: group.permissions.filter(
                    (perm) =>
                        perm.name.toLowerCase().includes(query) ||
                        perm.label.toLowerCase().includes(query) ||
                        t(perm.label).toLowerCase().includes(query) ||
                        group.label.toLowerCase().includes(query) ||
                        t(group.label).toLowerCase().includes(query),
                ),
            }))
            .filter((group) => group.permissions.length > 0);
    }, [activeTab, pageGroups, resourceGroups, search, t]);

    const allSelected =
        allPermissionIds.length > 0 &&
        allPermissionIds.every((id) => selectedSet.has(id));

    const toggleAll = () => {
        if (isSuperAdmin) return;
        form.setData('permissions', allSelected ? [] : allPermissionIds);
    };

    const toggleGroup = (group: PermissionGroup) => {
        if (isSuperAdmin) return;
        const ids = group.permissions.map((p) => p.id);
        const groupAllSelected = ids.every((id) => selectedSet.has(id));
        const next = new Set(form.data.permissions);
        if (groupAllSelected) {
            ids.forEach((id) => next.delete(id));
        } else {
            ids.forEach((id) => next.add(id));
        }
        form.setData('permissions', Array.from(next));
    };

    const togglePermission = (permissionId: number) => {
        if (isSuperAdmin) return;
        const next = new Set(form.data.permissions);
        if (next.has(permissionId)) {
            next.delete(permissionId);
        } else {
            next.add(permissionId);
        }
        form.setData('permissions', Array.from(next));
    };

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        if (method === 'post') {
            form.post(submitUrl);
        } else {
            form.put(submitUrl);
        }
    };

    return (
        <form onSubmit={submit} className="space-y-6">
            <Card className="p-6">
                <div className="grid gap-4 md:grid-cols-3">
                    <Field label={t('Role name')} error={form.errors.name}>
                        <Input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            placeholder="accountant"
                            disabled={isSuperAdmin}
                            required
                        />
                    </Field>

                    <Field label={t('Guard')}>
                        <Input value={initialGuard} disabled />
                    </Field>

                    <div className="flex flex-col justify-end">
                        <div className="flex items-center justify-between rounded-lg border border-slate-200 bg-slate-50 px-3.5 py-2.5 dark:border-slate-800 dark:bg-slate-800/50">
                            <div>
                                <p className="text-sm font-medium text-slate-900 dark:text-white">
                                    {t('Select all')}
                                </p>
                                <p className="text-xs text-slate-500 dark:text-slate-400">
                                    {form.data.permissions.length} / {allPermissionIds.length}
                                </p>
                            </div>
                            <button
                                type="button"
                                role="switch"
                                aria-checked={allSelected}
                                disabled={isSuperAdmin}
                                onClick={toggleAll}
                                className={`relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors disabled:cursor-not-allowed disabled:opacity-60 ${
                                    allSelected ? 'bg-teal-700 dark:bg-teal-600' : 'bg-slate-300 dark:bg-slate-700'
                                }`}
                            >
                                <span
                                    className={`pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow-xs transition-transform ${
                                        allSelected ? 'ltr:translate-x-5 rtl:-translate-x-5' : 'translate-x-0'
                                    }`}
                                />
                            </button>
                        </div>
                    </div>
                </div>

                {isSuperAdmin && (
                    <div className="mt-4 rounded-lg border border-amber-200 bg-amber-50 px-4 py-2.5 text-sm text-amber-800 dark:border-amber-800/60 dark:bg-amber-950/40 dark:text-amber-300">
                        {t('Super Admin always has all permissions.')}
                    </div>
                )}
            </Card>

            <div className="space-y-4">
                <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <div className="inline-flex rounded-lg border border-slate-200 bg-white p-1 dark:border-slate-800 dark:bg-slate-900">
                        <button
                            type="button"
                            onClick={() => setActiveTab('resource')}
                            className={`flex items-center gap-2 rounded-md px-3.5 py-1.5 text-sm font-medium transition-colors ${
                                activeTab === 'resource'
                                    ? 'bg-teal-700 text-white dark:bg-teal-600'
                                    : 'text-slate-600 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800'
                            }`}
                        >
                            {t('Resources')}
                            <span
                                className={`rounded-full px-1.5 py-0.5 text-xs ${
                                    activeTab === 'resource'
                                        ? 'bg-white/20 text-white'
                                        : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300'
                                }`}
                            >
                                {resourceCount}
                            </span>
                        </button>
                        <button
                            type="button"
                            onClick={() => setActiveTab('page')}
                            className={`flex items-center gap-2 rounded-md px-3.5 py-1.5 text-sm font-medium transition-colors ${
                                activeTab === 'page'
                                    ? 'bg-teal-700 text-white dark:bg-teal-600'
                                    : 'text-slate-600 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800'
                            }`}
                        >
                            {t('Pages')}
                            <span
                                className={`rounded-full px-1.5 py-0.5 text-xs ${
                                    activeTab === 'page'
                                        ? 'bg-white/20 text-white'
                                        : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300'
                                }`}
                            >
                                {pageCount}
                            </span>
                        </button>
                    </div>

                    <div className="w-full sm:w-64">
                        <Input
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder={t('Search permissions...')}
                        />
                    </div>
                </div>

                {visibleGroups.length === 0 ? (
                    <Card className="p-8 text-center text-sm text-slate-500 dark:text-slate-400">
                        {t('No permissions match your search.')}
                    </Card>
                ) : (
                    <div className="grid gap-4 lg:grid-cols-2">
                        {visibleGroups.map((group) => {
                            const selectedInGroup = group.permissions.filter((p) =>
                                selectedSet.has(p.id),
                            ).length;
                            const groupAllSelected =
                                group.permissions.length > 0 &&
                                selectedInGroup === group.permissions.length;

                            return (
                                <Card key={group.key} className="overflow-hidden">
                                    <div className="flex items-center justify-between border-b border-slate-200 bg-slate-50 px-4 py-3 dark:border-slate-800 dark:bg-slate-800/40">
                                        <div className="flex items-center gap-2">
                                            <h3 className="text-sm font-semibold text-slate-900 dark:text-white">
                                                {t(group.label)}
                                            </h3>
                                            <span className="rounded-full bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-700 dark:bg-teal-950/60 dark:text-teal-300">
                                                {selectedInGroup}/{group.permissions.length}
                                            </span>
                                        </div>
                                        <button
                                            type="button"
                                            disabled={isSuperAdmin}
                                            onClick={() => toggleGroup(group)}
                                            className="text-xs font-medium text-teal-700 hover:underline disabled:cursor-not-allowed disabled:opacity-50 dark:text-teal-400"
                                        >
                                            {groupAllSelected ? t('Deselect all') : t('Select all')}
                                        </button>
                                    </div>

                                    <div className="grid grid-cols-2 gap-3 p-4 sm:grid-cols-3">
                                        {group.permissions.map((perm) => {
                                            const checked = selectedSet.has(perm.id);
                                            return (
                                                <label
                                                    key={perm.id}
                                                    className={`flex cursor-pointer items-start gap-2 rounded-lg border px-2.5 py-2 text-xs transition-colors ${
                                                        checked
                                                            ? 'border-teal-200 bg-teal-50/70 text-teal-900 dark:border-teal-800 dark:bg-teal-950/40 dark:text-teal-200'
                                                            : 'border-slate-200 bg-white text-slate-700 hover:bg-slate-50 dark:border-slate-800 dark:bg-slate-900 dark:text-slate-300 dark:hover:bg-slate-800/60'
                                                    } ${isSuperAdmin ? 'cursor-not-allowed opacity-80' : ''}`}
                                                >
                                                    <input
                                                        type="checkbox"
                                                        checked={checked}
                                                        disabled={isSuperAdmin}
                                                        onChange={() => togglePermission(perm.id)}
                                                        className="mt-0.5 rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                                                    />
                                                    <span className="font-medium leading-tight">
                                                        {t(perm.label)}
                                                    </span>
                                                </label>
                                            );
                                        })}
                                    </div>
                                </Card>
                            );
                        })}
                    </div>
                )}
            </div>

            <div className="flex justify-end gap-2">
                <LinkButton href="/roles" variant="secondary">
                    {t('Cancel')}
                </LinkButton>
                <Button type="submit" disabled={form.processing}>
                    {form.processing ? t('Saving...') : t('Save')}
                </Button>
            </div>
        </form>
    );
}
