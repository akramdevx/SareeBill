import { Head, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { GlobeIcon, LockIcon, MoonIcon, SunIcon } from '@/components/Icons';
import { Button, Card, Field, Input } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/lib/types';

export default function Login() {
    const { props } = usePage<SharedProps>();
    const { t, locale, dir } = useT();
    const [dark, setDark] = useState(() =>
        typeof document !== 'undefined' ? document.documentElement.classList.contains('dark') : false,
    );
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = dir;
    }, [locale, dir]);

    useEffect(() => {
        const stored = localStorage.getItem('sareebill-theme');
        const prefersDark =
            stored === 'dark' ||
            (stored === null && window.matchMedia('(prefers-color-scheme: dark)').matches);
        setDark(prefersDark);
        document.documentElement.classList.toggle('dark', prefersDark);
    }, []);

    const toggleTheme = () => {
        const next = !dark;
        setDark(next);
        document.documentElement.classList.toggle('dark', next);
        document.documentElement.style.backgroundColor = next ? '#020617' : '#f8fafc';
        document.documentElement.style.colorScheme = next ? 'dark' : 'light';
        localStorage.setItem('sareebill-theme', next ? 'dark' : 'light');
    };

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
            <div className="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-slate-50 px-4 py-12 dark:bg-slate-950">
                <div className="pointer-events-none absolute -top-40 left-1/2 h-96 w-[44rem] -translate-x-1/2 rounded-full bg-teal-500/10 blur-3xl dark:bg-teal-500/15" />

                <div className="relative z-10 mb-5 flex w-full max-w-md items-center justify-end gap-2">
                    <button
                        type="button"
                        onClick={toggleTheme}
                        aria-label={dark ? t('Light mode') : t('Dark mode')}
                        className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-200 bg-white/90 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-2xs backdrop-blur-sm transition-colors hover:bg-slate-100 dark:border-slate-800 dark:bg-slate-900/90 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                        {dark ? (
                            <SunIcon className="h-3.5 w-3.5 text-amber-400" />
                        ) : (
                            <MoonIcon className="h-3.5 w-3.5 text-slate-500" />
                        )}
                    </button>
                    <button
                        type="button"
                        onClick={switchLocale}
                        className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-200 bg-white/90 px-3 py-1.5 text-xs font-medium text-slate-700 shadow-2xs backdrop-blur-sm transition-colors hover:bg-slate-100 dark:border-slate-800 dark:bg-slate-900/90 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                        <GlobeIcon className="h-3.5 w-3.5" />
                        {locale === 'ar' ? 'English' : 'العربية'}
                    </button>
                </div>

                <Card className="relative z-10 w-full max-w-md p-8 shadow-lg shadow-slate-900/5 dark:shadow-none">
                    <div className="mb-7 flex flex-col items-center text-center">
                        <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-2xl bg-gradient-to-br from-teal-600 to-teal-800 text-xl font-bold text-white shadow-md shadow-teal-900/20">
                            S
                        </div>
                        <h1 className="text-2xl font-bold tracking-tight text-slate-900 dark:text-white">
                            {locale === 'ar' ? 'سريع بيل' : props.name || 'SareeBill'}
                        </h1>
                        <p className="mt-1.5 text-sm text-slate-500 dark:text-slate-400">
                            {t('Sign in to manage your invoices and ledger.')}
                        </p>
                    </div>

                    <form onSubmit={submit} className="space-y-4">
                        <Field label={t('Email')} error={form.errors.email}>
                            <Input
                                type="email"
                                autoComplete="email"
                                placeholder="admin@admin.com"
                                required
                                value={form.data.email}
                                onChange={(e) => form.setData('email', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Password')} error={form.errors.password}>
                            <Input
                                type="password"
                                autoComplete="current-password"
                                placeholder="••••••••••••"
                                required
                                value={form.data.password}
                                onChange={(e) => form.setData('password', e.target.value)}
                            />
                        </Field>
                        <label className="flex cursor-pointer items-center gap-2 text-sm text-slate-600 dark:text-slate-400">
                            <input
                                type="checkbox"
                                checked={form.data.remember}
                                onChange={(e) => form.setData('remember', e.target.checked)}
                                className="rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                            />
                            {t('Remember me')}
                        </label>
                        <Button type="submit" className="w-full py-2.5" disabled={form.processing}>
                            <LockIcon className="h-4 w-4" />
                            {t('Sign in')}
                        </Button>
                    </form>
                </Card>
            </div>
        </>
    );
}
