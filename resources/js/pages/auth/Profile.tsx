import { Head, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { Button, Card, Field, Input, PageHeader } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { AuthUser } from '@/lib/types';

export default function Profile({ user }: { user: AuthUser }) {
    const { t } = useT();
    const profileForm = useForm({
        name: user.name,
        email: user.email,
    });
    const passwordForm = useForm({
        current_password: '',
        password: '',
        password_confirmation: '',
    });

    const saveProfile = (e: React.FormEvent) => {
        e.preventDefault();
        profileForm.put('/profile');
    };

    const savePassword = (e: React.FormEvent) => {
        e.preventDefault();
        passwordForm.put('/profile/password', {
            onSuccess: () => passwordForm.reset(),
        });
    };

    return (
        <AppShell>
            <Head title={t('Profile')} />
            <PageHeader title={t('Profile')} />

            <div className="grid max-w-4xl gap-6">
                <Card className="p-6">
                    <form onSubmit={saveProfile} className="space-y-4">
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={t('Name')} error={profileForm.errors.name}>
                                <Input
                                    value={profileForm.data.name}
                                    onChange={(e) => profileForm.setData('name', e.target.value)}
                                    required
                                />
                            </Field>
                            <Field label={t('Email')} error={profileForm.errors.email}>
                                <Input
                                    type="email"
                                    value={profileForm.data.email}
                                    onChange={(e) => profileForm.setData('email', e.target.value)}
                                    required
                                />
                            </Field>
                        </div>
                        <div className="flex justify-end">
                            <Button type="submit" disabled={profileForm.processing}>
                                {t('Save')}
                            </Button>
                        </div>
                    </form>
                </Card>

                <Card className="p-6">
                    <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                        {t('Update password')}
                    </h2>
                    <form onSubmit={savePassword} className="space-y-4">
                        <Field
                            label={t('Current password')}
                            error={passwordForm.errors.current_password}
                        >
                            <Input
                                type="password"
                                autoComplete="current-password"
                                value={passwordForm.data.current_password}
                                onChange={(e) =>
                                    passwordForm.setData('current_password', e.target.value)
                                }
                                required
                            />
                        </Field>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={t('New password')} error={passwordForm.errors.password}>
                                <Input
                                    type="password"
                                    autoComplete="new-password"
                                    value={passwordForm.data.password}
                                    onChange={(e) =>
                                        passwordForm.setData('password', e.target.value)
                                    }
                                    required
                                />
                            </Field>
                            <Field
                                label={t('Confirm password')}
                                error={passwordForm.errors.password_confirmation}
                            >
                                <Input
                                    type="password"
                                    autoComplete="new-password"
                                    value={passwordForm.data.password_confirmation}
                                    onChange={(e) =>
                                        passwordForm.setData(
                                            'password_confirmation',
                                            e.target.value,
                                        )
                                    }
                                    required
                                />
                            </Field>
                        </div>
                        <div className="flex justify-end">
                            <Button type="submit" disabled={passwordForm.processing}>
                                {t('Update password')}
                            </Button>
                        </div>
                    </form>
                </Card>
            </div>
        </AppShell>
    );
}
