import { Head, router, useForm, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import { Button, Card, Field, Input } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/lib/types';

export default function Login() {
    const { props } = usePage<SharedProps>();
    const { t, locale, dir } = useT();
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = dir;
    }, [locale, dir]);

    const switchLocale = () => {
        router.post('/locale', { locale: locale === 'ar' ? 'en' : 'ar' }, { preserveScroll: true });
    };

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post('/login');
    };

    return (
        <>
            <Head title={t('Sign in')} />
            <div className="flex min-h-screen flex-col items-center justify-center bg-slate-50 px-4 py-12 dark:bg-slate-950">
                <div className="mb-4 flex w-full max-w-md justify-end">
                    <button
                        type="button"
                        onClick={switchLocale}
                        className="rounded-lg border border-slate-200 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                        {locale === 'ar' ? 'English' : 'العربية'}
                    </button>
                </div>
                <Card className="w-full max-w-md p-8">
                    <div className="mb-6 flex items-center gap-3">
                        <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-teal-700 text-lg font-bold text-white">
                            S
                        </div>
                        <div>
                            <h1 className="text-xl font-semibold text-slate-900 dark:text-white">
                                {props.name || 'SareeBill'}
                            </h1>
                            <p className="text-xs text-slate-500 dark:text-slate-400">
                                {t('Sign in to manage your invoices and ledger.')}
                            </p>
                        </div>
                    </div>

                    <form onSubmit={submit} className="space-y-4">
                        <Field label={t('Email')} error={form.errors.email}>
                            <Input
                                type="email"
                                autoComplete="email"
                                required
                                value={form.data.email}
                                onChange={(e) => form.setData('email', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Password')} error={form.errors.password}>
                            <Input
                                type="password"
                                autoComplete="current-password"
                                required
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                            />
                        </Field>
                        <label className="flex items-center gap-2 text-sm text-slate-600 dark:text-slate-400">
                            <input
                                type="checkbox"
                                checked={form.data.remember}
                                onChange={(e) => form.setData('remember', e.target.checked)}
                                className="rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                            />
                            {t('Remember me')}
                        </label>
                        <Button type="submit" className="w-full" disabled={form.processing}>
                            {t('Sign in')}
                        </Button>
                    </form>
                </Card>
            </div>
        </>
    );
}
