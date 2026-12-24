import { Link, router, usePage } from '@inertiajs/react';
import { type ComponentType, type ReactNode, type SVGProps, useEffect, useState } from 'react';

import {
    CheckCircleIcon,
    CustomersIcon,
    DashboardIcon,
    GlobeIcon,
    InvoiceIcon,
    LogOutIcon,
    MenuIcon,
    MoonIcon,
    PaymentsIcon,
    ProductsIcon,
    ReportsIcon,
    SettingsIcon,
    ShieldIcon,
    SunIcon,
    UsersIcon,
} from '@/components/Icons';
import { useT } from '@/lib/i18n';
import type { SharedProps } from '@/lib/types';

interface NavItem {
    href: string;
    label: string;
    icon: ComponentType<SVGProps<SVGSVGElement>>;
    match: (url: string) => boolean;
}

const INVOICING_NAV: NavItem[] = [
    {
        href: '/',
        label: 'Dashboard',
        icon: DashboardIcon,
        match: (u) => u === '/' || u === '/dashboard',
    },
    {
        href: '/invoices',
        label: 'Invoices',
        icon: InvoiceIcon,
        match: (u) => u.startsWith('/invoices'),
    },
    {
        href: '/customers',
        label: 'Customers',
        icon: CustomersIcon,
        match: (u) => u.startsWith('/customers'),
    },
    {
        href: '/products',
        label: 'Products & Services',
        icon: ProductsIcon,
        match: (u) => u.startsWith('/products'),
    },
    {
        href: '/payments',
        label: 'Payments',
        icon: PaymentsIcon,
        match: (u) => u.startsWith('/payments'),
    },
    {
        href: '/reports',
        label: 'Reports',
        icon: ReportsIcon,
        match: (u) => u.startsWith('/reports'),
    },
];

const ADMIN_NAV: NavItem[] = [
    {
        href: '/users',
        label: 'Users',
        icon: UsersIcon,
        match: (u) => u.startsWith('/users'),
    },
    {
        href: '/roles',
        label: 'Roles',
        icon: ShieldIcon,
        match: (u) => u.startsWith('/roles'),
    },
    {
        href: '/settings',
        label: 'Settings',
        icon: SettingsIcon,
        match: (u) => u.startsWith('/settings'),
    },
];

function initialsOf(name: string): string {
    return name
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase() ?? '')
        .join('') || 'U';
}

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
            <p className="mb-2 px-3 text-[11px] font-semibold tracking-wider text-slate-400 uppercase dark:text-slate-500">
                {t(title)}
            </p>
            {items.map((item) => {
                const active = item.match(pathname);
                const Icon = item.icon;
                return (
                    <Link
                        key={item.href}
                        href={item.href}
                        onClick={() => setMenuOpen(false)}
                        className={`group relative flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition-all ${
                            active
                                ? 'bg-teal-700 text-white shadow-sm shadow-teal-900/15 dark:bg-teal-600'
                                : 'text-slate-600 hover:bg-slate-100/90 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-800/70 dark:hover:text-slate-100'
                        }`}
                    >
                        <Icon
                            className={`h-[18px] w-[18px] shrink-0 transition-colors ${
                                active
                                    ? 'text-white'
                                    : 'text-slate-400 group-hover:text-slate-700 dark:text-slate-500 dark:group-hover:text-slate-200'
                            }`}
                        />
                        <span className="truncate">{t(item.label)}</span>
                    </Link>
                );
            })}
        </div>
    );

    const sidebarContent = (
        <div className="flex h-full flex-col bg-white dark:bg-slate-900">
            <div className="flex h-16 items-center gap-3 border-b border-slate-100 px-5 dark:border-slate-800/80">
                <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-teal-600 to-teal-800 text-sm font-bold text-white shadow-sm shadow-teal-900/20">
                    S
                </div>
                <div className="min-w-0">
                    <span className="block truncate text-base font-bold tracking-tight text-slate-900 dark:text-white">
                        {props.name || 'SareeBill'}
                    </span>
                    <span className="block truncate text-[11px] font-medium text-slate-400 dark:text-slate-500">
                        {t('Invoicing')}
                    </span>
                </div>
            </div>

            <nav className="flex-1 space-y-6 overflow-y-auto px-3 py-5">
                {renderGroup('Invoicing', INVOICING_NAV)}
                {renderGroup('Administration', ADMIN_NAV)}
            </nav>

            <div className="space-y-3 border-t border-slate-100 p-3 dark:border-slate-800/80">
                <div className="grid grid-cols-2 gap-2">
                    <button
                        type="button"
                        onClick={switchLocale}
                        className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-xl border border-slate-200 bg-slate-50/70 px-2.5 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700/80 dark:bg-slate-800/50 dark:text-slate-300 dark:hover:bg-slate-800"
                    >
                        <GlobeIcon className="h-3.5 w-3.5" />
                        {locale === 'ar' ? 'English' : 'العربية'}
                    </button>
                    <button
                        type="button"
                        onClick={toggleTheme}
                        className="inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-xl border border-slate-200 bg-slate-50/70 px-2.5 py-1.5 text-xs font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700/80 dark:bg-slate-800/50 dark:text-slate-300 dark:hover:bg-slate-800"
                    >
                        {dark ? (
                            <SunIcon className="h-3.5 w-3.5 text-amber-400" />
                        ) : (
                            <MoonIcon className="h-3.5 w-3.5 text-slate-500" />
                        )}
                        {dark ? t('Light mode') : t('Dark mode')}
                    </button>
                </div>

                {user && (
                    <div className="rounded-xl border border-slate-200/70 bg-slate-50/80 p-2.5 dark:border-slate-800 dark:bg-slate-800/50">
                        <div className="flex items-center gap-2.5">
                            <Link
                                href="/profile"
                                onClick={() => setMenuOpen(false)}
                                className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-teal-100 text-xs font-bold text-teal-800 dark:bg-teal-950 dark:text-teal-300"
                            >
                                {initialsOf(user.name)}
                            </Link>
                            <div className="min-w-0 flex-1">
                                <Link
                                    href="/profile"
                                    onClick={() => setMenuOpen(false)}
                                    className="block truncate text-sm font-semibold text-slate-900 hover:text-teal-700 dark:text-white dark:hover:text-teal-400"
                                >
                                    {user.name}
                                </Link>
                                <p className="truncate text-[11px] text-slate-500 dark:text-slate-400">
                                    {user.is_owner ? t('Owner') : user.roles?.[0] ?? t('Staff')}
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={logout}
                                title={t('Sign out')}
                                aria-label={t('Sign out')}
                                className="cursor-pointer rounded-lg p-1.5 text-slate-400 transition-colors hover:bg-rose-50 hover:text-rose-600 dark:hover:bg-rose-950/50 dark:hover:text-rose-400"
                            >
                                <LogOutIcon className="h-4 w-4" />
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
                    className="fixed inset-0 z-30 bg-slate-950/50 backdrop-blur-xs lg:hidden"
                />
            )}

            <aside
                className={`fixed inset-y-0 start-0 z-40 w-64 border-e border-slate-200/80 bg-white shadow-sm transition-transform lg:translate-x-0 dark:border-slate-800/80 dark:bg-slate-900 ${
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
                <header className="sticky top-0 z-20 flex h-14 items-center justify-between border-b border-slate-200/80 bg-white/85 px-4 backdrop-blur-md lg:hidden dark:border-slate-800/80 dark:bg-slate-900/85">
                    <button
                        type="button"
                        onClick={() => setMenuOpen(true)}
                        aria-label="Open menu"
                        className="rounded-lg border border-slate-200 p-2 text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                        <MenuIcon className="h-4 w-4" />
                    </button>
                    <div className="flex items-center gap-2">
                        <div className="flex h-7 w-7 items-center justify-center rounded-lg bg-gradient-to-br from-teal-600 to-teal-800 text-xs font-bold text-white">
                            S
                        </div>
                        <span className="text-sm font-bold text-slate-900 dark:text-white">
                            {props.name || 'SareeBill'}
                        </span>
                    </div>
                    <button
                        type="button"
                        onClick={switchLocale}
                        className="rounded-lg border border-slate-200 px-2.5 py-1 text-xs font-semibold text-slate-700 dark:border-slate-700 dark:text-slate-200"
                    >
                        {locale === 'ar' ? 'EN' : 'AR'}
                    </button>
                </header>

                <main className="mx-auto max-w-7xl px-4 py-6 sm:px-6 lg:px-8">
                    {props.status && (
                        <div className="mb-5 flex items-center gap-2.5 rounded-xl border border-teal-200/80 bg-teal-50 px-4 py-3 text-sm font-medium text-teal-800 shadow-2xs dark:border-teal-800/70 dark:bg-teal-950/50 dark:text-teal-200">
                            <CheckCircleIcon className="h-4 w-4 shrink-0 text-teal-600 dark:text-teal-400" />
                            <span>{props.status}</span>
                        </div>
                    )}
                    {children}
                </main>
            </div>
        </div>
    );
}
