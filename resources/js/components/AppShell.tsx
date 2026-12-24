import { Link, router, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';

import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/lib/types';

interface NavItem {
    href: string;
    label: string;
    match: (url: string) => boolean;
}

const INVOICING_NAV: NavItem[] = [
    { href: '/', label: 'Dashboard', match: (u) => u === '/' || u === '/dashboard' },
    { href: '/invoices', label: 'Invoices', match: (u) => u.startsWith('/invoices') },
    { href: '/customers', label: 'Customers', match: (u) => u.startsWith('/customers') },
    { href: '/products', label: 'Products & Services', match: (u) => u.startsWith('/products') },
    { href: '/payments', label: 'Payments', match: (u) => u.startsWith('/payments') },
    { href: '/reports', label: 'Reports', match: (u) => u.startsWith('/reports') },
];

const ADMIN_NAV: NavItem[] = [
    { href: '/users', label: 'Users', match: (u) => u.startsWith('/users') },
    { href: '/roles', label: 'Roles', match: (u) => u.startsWith('/roles') },
    { href: '/settings', label: 'Settings', match: (u) => u.startsWith('/settings') },
];

export function AppShell({ children }: { children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const { t, locale, dir } = useT();
    const [menuOpen, setMenuOpen] = useState(false);
    const [dark, setDark] = useState(false);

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
        localStorage.setItem('sareebill-theme', next ? 'dark' : 'light');
    };

    const switchLocale = () => {
        router.post('/locale', { locale: locale === 'ar' ? 'en' : 'ar' }, { preserveScroll: true });
    };

    const logout = () => {
        router.post('/logout');
    };

    const pathname = url.split('?')[0];
    const user = props.auth?.user;

    const renderGroup = (title: string, items: NavItem[]) => (
        <div className="space-y-1">
            <p className="px-3 text-xs font-semibold tracking-wider text-slate-400 uppercase dark:text-slate-500">
                {t(title)}
            </p>
            {items.map((item) => {
                const active = item.match(pathname);
                return (
                    <Link
                        key={item.href}
                        href={item.href}
                        onClick={() => setMenuOpen(false)}
                        className={`block rounded-lg px-3 py-2 text-sm font-medium transition-colors ${
                            active
                                ? 'bg-teal-700 text-white shadow-xs dark:bg-teal-600'
                                : 'text-slate-700 hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800'
                        }`}
                    >
                        {t(item.label)}
                    </Link>
                );
            })}
        </div>
    );

    const sidebarContent = (
        <div className="flex h-full flex-col">
            <div className="flex h-16 items-center gap-2.5 border-b border-slate-200 px-5 dark:border-slate-800">
                <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-teal-700 text-sm font-bold text-white">
                    S
                </div>
                <span className="truncate text-base font-semibold tracking-tight text-slate-900 dark:text-white">
                    {props.name || 'SareeBill'}
                </span>
            </div>

            <nav className="flex-1 space-y-6 overflow-y-auto px-3 py-5">
                {renderGroup('Invoicing', INVOICING_NAV)}
                {renderGroup('Administration', ADMIN_NAV)}
            </nav>

            <div className="space-y-2 border-t border-slate-200 p-3 dark:border-slate-800">
                <div className="grid grid-cols-2 gap-2">
                    <button
                        type="button"
                        onClick={switchLocale}
                        className="rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
                    >
                        {locale === 'ar' ? 'English' : 'العربية'}
                    </button>
                    <button
                        type="button"
                        onClick={toggleTheme}
                        className="rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
                    >
                        {dark ? t('Light mode') : t('Dark mode')}
                    </button>
                </div>

                {user && (
                    <div className="rounded-lg bg-slate-100 px-3 py-2 dark:bg-slate-800/80">
                        <Link
                            href="/profile"
                            onClick={() => setMenuOpen(false)}
                            className="block truncate text-sm font-medium text-slate-900 hover:text-teal-700 dark:text-white dark:hover:text-teal-400"
                        >
                            {user.name}
                        </Link>
                        <p className="truncate text-xs text-slate-500 dark:text-slate-400">
                            {user.email}
                        </p>
                        <div className="mt-2 flex items-center justify-between gap-2 text-xs">
                            <Link
                                href="/profile"
                                className="font-medium text-teal-700 hover:underline dark:text-teal-400"
                            >
                                {t('Profile')}
                            </Link>
                            <button
                                type="button"
                                onClick={logout}
                                className="font-medium text-rose-600 hover:underline dark:text-rose-400"
                            >
                                {t('Sign out')}
                            </button>
                        </div>
                    </div>
                )}
            </div>
        </div>
    );

    return (
        <div className="min-h-screen bg-slate-50 dark:bg-slate-950">
            {menuOpen && (
                <button
                    type="button"
                    aria-label="Close menu"
                    onClick={() => setMenuOpen(false)}
                    className="fixed inset-0 z-30 bg-slate-950/50 lg:hidden"
                />
            )}

            <aside
                className={`fixed inset-y-0 start-0 z-40 w-64 border-e border-slate-200 bg-white transition-transform lg:translate-x-0 dark:border-slate-800 dark:bg-slate-900 ${
                    menuOpen
                        ? 'translate-x-0'
                        : dir === 'rtl'
                          ? 'translate-x-full'
                          : '-translate-x-full'
                }`}
            >
                {sidebarContent}
            </aside>

            <div className="lg:ps-64">
                <header className="sticky top-0 z-20 flex h-14 items-center justify-between border-b border-slate-200 bg-white/90 px-4 backdrop-blur-sm lg:hidden dark:border-slate-800 dark:bg-slate-900/90">
                    <button
                        type="button"
                        onClick={() => setMenuOpen(true)}
                        className="rounded-lg border border-slate-200 px-3 py-1.5 text-sm font-medium text-slate-700 dark:border-slate-700 dark:text-slate-200"
                    >
                        ☰
                    </button>
                    <span className="text-sm font-semibold text-slate-900 dark:text-white">
                        {props.name || 'SareeBill'}
                    </span>
                    <button
                        type="button"
                        onClick={switchLocale}
                        className="rounded-lg border border-slate-200 px-2.5 py-1 text-xs font-medium text-slate-700 dark:border-slate-700 dark:text-slate-200"
                    >
                        {locale === 'ar' ? 'EN' : 'AR'}
                    </button>
                </header>

                <main className="mx-auto max-w-7xl px-4 py-6 sm:px-6 lg:px-8">
                    {props.status && (
                        <div className="mb-5 rounded-lg border border-teal-200 bg-teal-50 px-4 py-3 text-sm font-medium text-teal-800 dark:border-teal-800 dark:bg-teal-950/60 dark:text-teal-200">
                            {props.status}
                        </div>
                    )}
                    {children}
                </main>
            </div>
        </div>
    );
}
