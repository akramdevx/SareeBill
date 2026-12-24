import { Head, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { Button, Card, Field, Input, LinkButton, PageHeader } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { RoleItem } from '@/lib/types';

interface UserEditData {
    id: number;
    name: string;
    email: string;
    is_owner: boolean;
    role_ids: number[];
}

export default function UsersEdit({ user, roles }: { user: UserEditData; roles: RoleItem[] }) {
    const { t } = useT();
    const form = useForm({
        name: user.name,
        email: user.email,
        password: '',
        roles: user.role_ids,
    });

    const toggleRole = (roleId: number) => {
        const next = form.data.roles.includes(roleId)
            ? form.data.roles.filter((id) => id !== roleId)
            : [...form.data.roles, roleId];
        form.setData('roles', next);
    };

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            password: data.password ? data.password : null,
        }));
        form.put(`/users/${user.id}`);
    };

    return (
        <AppShell>
            <Head title={`${t('Edit user')} — ${user.name}`} />
            <PageHeader
                title={user.name}
                actions={
                    <LinkButton href="/users" variant="secondary">
                        {t('Back')}
                    </LinkButton>
                }
            />
            <Card className="max-w-2xl p-6">
                <form onSubmit={submit} className="space-y-4">
                    <Field label={t('Name')} error={form.errors.name}>
                        <Input
                            value={form.data.name}
                            onChange={(e) => form.setData('name', e.target.value)}
                            required
                        />
                    </Field>
                    <Field label={t('Email')} error={form.errors.email}>
                        <Input
                            type="email"
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                            required
                        />
                    </Field>
                    <Field
                        label={t('New password')}
                        hint={t('Leave blank to keep current password.')}
                        error={form.errors.password}
                    >
                        <Input
                            type="password"
                            autoComplete="new-password"
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                        />
                    </Field>
                    {roles.length > 0 && (
                        <Field label={t('Roles')}>
                            <div className="flex flex-wrap gap-3 pt-1">
                                {roles.map((role) => (
                                    <label
                                        key={role.id}
                                        className="inline-flex items-center gap-2 text-sm text-slate-700 dark:text-slate-300"
                                    >
                                        <input
                                            type="checkbox"
                                            checked={form.data.roles.includes(role.id)}
                                            onChange={() => toggleRole(role.id)}
                                            className="rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                                        />
                                        {role.name}
                                    </label>
                                ))}
                            </div>
                        </Field>
                    )}
                    <div className="flex justify-end gap-2">
                        <LinkButton href="/users" variant="secondary">
                            {t('Cancel')}
                        </LinkButton>
                        <Button type="submit" disabled={form.processing}>
                            {t('Save')}
                        </Button>
                    </div>
                </form>
            </Card>
        </AppShell>
    );
}
