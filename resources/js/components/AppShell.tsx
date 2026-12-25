import { Link, router, usePage } from '@inertiajs/react';
import {
    type ComponentType,
    type ReactNode,
    type SVGProps,
    useEffect,
    useMemo,
    useRef,
    useState,
} from 'react';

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
    SearchIcon,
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
    permission?: string;
}

interface SearchHit {
    id: number;
    label: string;
    sub: string;
    href: string;
    status?: string;
}

interface SearchResults {
    invoices: SearchHit[];
    customers: SearchHit[];
    products: SearchHit[];
    payments: SearchHit[];
}

const INVOICING_NAV: NavItem[] = [
    {
        href: '/',
        label: 'Dashboard',
        icon: DashboardIcon,
        match: (u) => u === '/' || u === '/dashboard',
        permission: 'view_dashboard',
    },
    {
        href: '/invoices',
        label: 'Invoices',
        icon: InvoiceIcon,
        match: (u) => u.startsWith('/invoices'),
        permission: 'view_any_invoice',
    },
    {
        href: '/customers',
        label: 'Customers',
        icon: CustomersIcon,
        match: (u) => u.startsWith('/customers'),
        permission: 'view_any_customer',
    },
    {
        href: '/products',
        label: 'Products & Services',
        icon: ProductsIcon,
        match: (u) => u.startsWith('/products'),
        permission: 'view_any_product',
    },
    {
        href: '/payments',
        label: 'Payments',
        icon: PaymentsIcon,
        match: (u) => u.startsWith('/payments'),
        permission: 'view_any_payment',
    },
    {
        href: '/reports',
        label: 'Reports',
        icon: ReportsIcon,
        match: (u) => u.startsWith('/reports'),
        permission: 'view_reports',
    },
];

const ADMIN_NAV: NavItem[] = [
    {
        href: '/currencies',
        label: 'Currencies',
        icon: GlobeIcon,
        match: (u) => u.startsWith('/currencies'),
        permission: 'manage_settings',
    },
    {
        href: '/exchange-rates',
        label: 'Exchange rates',
        icon: PaymentsIcon,
        match: (u) => u.startsWith('/exchange-rates'),
        permission: 'manage_settings',
    },
    {
        href: '/users',
        label: 'Users',
        icon: UsersIcon,
        match: (u) => u.startsWith('/users'),
        permission: 'view_any_user',
    },
    {
        href: '/roles',
        label: 'Roles',
        icon: ShieldIcon,
        match: (u) => u.startsWith('/roles'),
        permission: 'view_any_role',
    },
    {
        href: '/settings',
        label: 'Settings',
        icon: SettingsIcon,
        match: (u) => u.startsWith('/settings'),
        permission: 'manage_settings',
    },
];

function initialsOf(name: string): string {
    return (
        name
            .trim()
            .split(/\s+/)
            .slice(0, 2)
            .map((part) => part[0]?.toUpperCase() ?? '')
            .join('') || 'U'
    );
}

export function AppShell({ children }: { children: ReactNode }) {
    const { props, url } = usePage<SharedProps>();
    const { t, locale, dir } = useT();
    const [menuOpen, setMenuOpen] = useState(false);
    const [profileOpen, setProfileOpen] = useState(false);
    const [searchOpen, setSearchOpen] = useState(false);
    const [searchQuery, setSearchQuery] = useState('');
    const [searching, setSearching] = useState(false);
    const [results, setResults] = useState<SearchResults>({
        invoices: [],
        customers: [],
        products: [],
        payments: [],
    });
    const [dark, setDark] = useState(() =>
        typeof document !== 'undefined' ? document.documentElement.classList.contains('dark') : false,
    );

    const profileRef = useRef<HTMLDivElement>(null);
    const searchInputRef = useRef<HTMLInputElement>(null);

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

    // Keyboard shortcut: Cmd/Ctrl + K opens global search; Escape closes overlays.
    useEffect(() => {
        const onKeyDown = (e: KeyboardEvent) => {
            if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
                e.preventDefault();
                setSearchOpen(true);
            } else if (e.key === 'Escape') {
                setSearchOpen(false);
                setProfileOpen(false);
            }
        };
        window.addEventListener('keydown', onKeyDown);
        return () => window.removeEventListener('keydown', onKeyDown);
    }, []);

    // Focus search input when modal opens.
    useEffect(() => {
        if (searchOpen) {
            setTimeout(() => searchInputRef.current?.focus(), 10);
        } else {
            setSearchQuery('');
            setResults({ invoices: [], customers: [], products: [], payments: [] });
        }
    }, [searchOpen]);

    // Close profile dropdown on outside click.
    useEffect(() => {
        if (!profileOpen) return;
        const onClick = (e: MouseEvent) => {
            if (profileRef.current && !profileRef.current.contains(e.target as Node)) {
                setProfileOpen(false);
            }
        };
        document.addEventListener('mousedown', onClick);
        return () => document.removeEventListener('mousedown', onClick);
    }, [profileOpen]);

    // Debounced backend global search.
    useEffect(() => {
        if (!searchOpen) return;
        const q = searchQuery.trim();
        if (!q) {
            setResults({ invoices: [], customers: [], products: [], payments: [] });
            setSearching(false);
            return;
        }

        const controller = new AbortController();
        const timer = setTimeout(async () => {
            setSearching(true);
            try {
                const res = await fetch(`/search?q=${encodeURIComponent(q)}`, {
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                });
                if (res.ok) {
                    const data: SearchResults = await res.json();
                    setResults(data);
                }
            } catch {
                // Ignore aborted requests.
            } finally {
                setSearching(false);
            }
        }, 180);

        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [searchQuery, searchOpen]);

    const user = props.auth?.user;

    const can = (permission?: string) =>
        !permission ||
        !!user?.is_owner ||
        !!user?.roles?.includes('super_admin') ||
        !!user?.permissions?.includes(permission);

    const visibleInvoicingNav = useMemo(
        () => INVOICING_NAV.filter((item) => can(item.permission)),
        [user],
    );
    const visibleAdminNav = useMemo(
        () => ADMIN_NAV.filter((item) => can(item.permission)),
        [user],
    );
    const visibleAllNav = useMemo(
        () => [...visibleInvoicingNav, ...visibleAdminNav],
        [visibleInvoicingNav, visibleAdminNav],
    );

    const filteredPages = useMemo(() => {
        const q = searchQuery.trim().toLowerCase();
        if (!q) return visibleAllNav;
        return visibleAllNav.filter(
            (item) =>
                item.label.toLowerCase().includes(q) || t(item.label).toLowerCase().includes(q),
        );
    }, [searchQuery, t, visibleAllNav]);

    const hasRemoteResults =
        results.invoices.length > 0 ||
        results.customers.length > 0 ||
        results.products.length > 0 ||
        results.payments.length > 0;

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

    const logout = () => {
        setProfileOpen(false);
        router.post('/logout');
    };

    const navigateFromSearch = (href: string) => {
        setSearchOpen(false);
        router.visit(href);
    };

    const pathname = url.split('?')[0];

    const renderGroup = (title: string, items: NavItem[]) =>
        items.length === 0 ? null : (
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
            <div className="flex h-16 shrink-0 items-center gap-3 border-b border-slate-100 px-5 dark:border-slate-800/80">
                <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br from-teal-600 to-teal-800 text-sm font-bold text-white shadow-sm shadow-teal-900/20">
                    S
                </div>
                <div className="min-w-0">
                    <span className="block truncate text-base font-bold tracking-tight text-slate-900 dark:text-white">
                        {locale === 'ar' ? 'سريع بيل' : props.name || 'SareeBill'}
                    </span>
                    <span className="block truncate text-[11px] font-medium text-slate-400 dark:text-slate-500">
                        {t('Invoicing')}
                    </span>
                </div>
            </div>

            <nav className="flex-1 space-y-6 overflow-y-auto px-3 py-5">
                {renderGroup('Invoicing', visibleInvoicingNav)}
                {renderGroup('Administration', visibleAdminNav)}
            </nav>
        </div>
    );

    const renderSearchGroup = (
        title: string,
        items: SearchHit[],
        Icon: ComponentType<SVGProps<SVGSVGElement>>,
    ) => {
        if (items.length === 0) return null;
        return (
            <div>
                <p className="mb-1.5 px-3 text-[11px] font-semibold tracking-wider text-slate-400 uppercase dark:text-slate-500">
                    {t(title)}
                </p>
                <div className="space-y-0.5">
                    {items.map((item) => (
                        <button
                            key={`${title}-${item.id}`}
                            type="button"
                            onClick={() => navigateFromSearch(item.href)}
                            className="flex w-full cursor-pointer items-center justify-between gap-3 rounded-xl px-3 py-2 text-start text-sm transition-colors hover:bg-slate-100 dark:hover:bg-slate-800"
                        >
                            <div className="flex min-w-0 items-center gap-2.5">
                                <Icon className="h-4 w-4 shrink-0 text-teal-600 dark:text-teal-400" />
                                <span className="truncate font-medium text-slate-900 dark:text-white">
                                    {item.label}
                                </span>
                                {item.sub && (
                                    <span className="truncate text-xs text-slate-500 dark:text-slate-400">
                                        {item.sub}
                                    </span>
                                )}
                            </div>
                        </button>
                    ))}
                </div>
            </div>
        );
    };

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
                <header className="sticky top-0 z-20 flex h-16 items-center justify-between gap-3 border-b border-slate-200/80 bg-white/85 px-4 backdrop-blur-md sm:px-6 lg:px-8 dark:border-slate-800/80 dark:bg-slate-900/85">
                    <div className="flex min-w-0 flex-1 items-center gap-3">
                        <button
                            type="button"
                            onClick={() => setMenuOpen(true)}
                            aria-label="Open menu"
                            className="shrink-0 cursor-pointer rounded-xl border border-slate-200 p-2 text-slate-600 transition-colors hover:bg-slate-100 lg:hidden dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
                        >
                            <MenuIcon className="h-4.5 w-4.5" />
                        </button>

                        <button
                            type="button"
                            onClick={() => setSearchOpen(true)}
                            className="flex w-full max-w-md cursor-pointer items-center justify-between gap-3 rounded-xl border border-slate-200/90 bg-slate-50/80 px-3.5 py-2 text-sm text-slate-500 transition-colors hover:border-teal-500/50 hover:bg-white dark:border-slate-700/80 dark:bg-slate-800/50 dark:text-slate-400 dark:hover:border-teal-500/50 dark:hover:bg-slate-800"
                        >
                            <span className="flex min-w-0 items-center gap-2.5">
                                <SearchIcon className="h-4 w-4 shrink-0 text-slate-400" />
                                <span className="truncate">{t('Search anything...')}</span>
                            </span>
                            <kbd className="hidden shrink-0 rounded-md border border-slate-200 bg-white px-1.5 py-0.5 font-sans text-[11px] font-medium text-slate-400 sm:inline-block dark:border-slate-700 dark:bg-slate-900 dark:text-slate-500">
                                ⌘K
                            </kbd>
                        </button>
                    </div>

                    <div className="flex shrink-0 items-center gap-2">
                        <button
                            type="button"
                            onClick={switchLocale}
                            title={t('Switch language')}
                            aria-label={t('Switch language')}
                            className="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-xl border border-slate-200/80 bg-white px-3 text-xs font-semibold text-slate-700 transition-colors hover:bg-slate-100 dark:border-slate-700/80 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                        >
                            <GlobeIcon className="h-4 w-4 text-slate-500 dark:text-slate-400" />
                            <span>{locale === 'ar' ? 'EN' : 'ع'}</span>
                        </button>

                        <button
                            type="button"
                            onClick={toggleTheme}
                            title={t('Toggle theme')}
                            aria-label={t('Toggle theme')}
                            className="inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-xl border border-slate-200/80 bg-white text-slate-600 transition-colors hover:bg-slate-100 dark:border-slate-700/80 dark:bg-slate-900 dark:text-slate-300 dark:hover:bg-slate-800"
                        >
                            {dark ? (
                                <SunIcon className="h-4.5 w-4.5 text-amber-400" />
                            ) : (
                                <MoonIcon className="h-4.5 w-4.5" />
                            )}
                        </button>

                        {user && (
                            <div ref={profileRef} className="relative">
                                <button
                                    type="button"
                                    onClick={() => setProfileOpen((open) => !open)}
                                    className="flex h-9 cursor-pointer items-center gap-2.5 rounded-xl border border-slate-200/80 bg-white ps-1 pe-2.5 transition-colors hover:bg-slate-50 dark:border-slate-700/80 dark:bg-slate-900 dark:hover:bg-slate-800"
                                >
                                    <div className="flex h-7 w-7 items-center justify-center rounded-lg bg-gradient-to-br from-teal-600 to-teal-800 text-xs font-bold text-white shadow-2xs">
                                        {initialsOf(user.name)}
                                    </div>
                                    <span className="hidden max-w-[120px] truncate text-xs font-semibold text-slate-800 sm:block dark:text-slate-100">
                                        {user.name}
                                    </span>
                                </button>

                                {profileOpen && (
                                    <div className="absolute end-0 top-11 z-50 w-60 overflow-hidden rounded-2xl border border-slate-200/80 bg-white p-1.5 shadow-xl shadow-slate-900/10 dark:border-slate-800 dark:bg-slate-900">
                                        <div className="border-b border-slate-100 px-3 py-2.5 dark:border-slate-800">
                                            <p className="truncate text-sm font-semibold text-slate-900 dark:text-white">
                                                {user.name}
                                            </p>
                                            <p className="truncate text-xs text-slate-500 dark:text-slate-400">
                                                {user.email}
                                            </p>
                                            <span className="mt-1.5 inline-flex rounded-full bg-teal-50 px-2 py-0.5 text-[11px] font-medium text-teal-700 dark:bg-teal-950/60 dark:text-teal-300">
                                                {user.is_owner
                                                    ? t('Owner')
                                                    : (user.roles?.[0] ?? t('Staff'))}
                                            </span>
                                        </div>

                                        <div className="py-1">
                                            <Link
                                                href="/profile"
                                                onClick={() => setProfileOpen(false)}
                                                className="flex items-center gap-2.5 rounded-xl px-3 py-2 text-sm text-slate-700 transition-colors hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
                                            >
                                                <UsersIcon className="h-4 w-4 text-slate-400" />
                                                {t('Profile')}
                                            </Link>
                                            {can('manage_settings') && (
                                                <Link
                                                    href="/settings"
                                                    onClick={() => setProfileOpen(false)}
                                                    className="flex items-center gap-2.5 rounded-xl px-3 py-2 text-sm text-slate-700 transition-colors hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
                                                >
                                                    <SettingsIcon className="h-4 w-4 text-slate-400" />
                                                    {t('Settings')}
                                                </Link>
                                            )}
                                        </div>

                                        <div className="border-t border-slate-100 pt-1 dark:border-slate-800">
                                            <button
                                                type="button"
                                                onClick={logout}
                                                className="flex w-full cursor-pointer items-center gap-2.5 rounded-xl px-3 py-2 text-start text-sm font-medium text-rose-600 transition-colors hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-950/40"
                                            >
                                                <LogOutIcon className="h-4 w-4" />
                                                {t('Sign out')}
                                            </button>
                                        </div>
                                    </div>
                                )}
                            </div>
                        )}
                    </div>
                </header>

                <main className="mx-auto max-w-7xl px-4 py-6 sm:px-6 lg:px-8">
                    {props.status && (
                        <div className="mb-5 flex items-center gap-2.5 rounded-xl border border-teal-200/80 bg-teal-50 px-4 py-3 text-sm font-medium text-teal-800 shadow-2xs dark:border-teal-800/70 dark:bg-teal-950/50 dark:text-teal-200">
                            <CheckCircleIcon className="h-4 w-4 shrink-0 text-teal-600 dark:text-teal-400" />
                            <span>{t(props.status)}</span>
                        </div>
                    )}
                    <div key={pathname} className="page-enter">
                        {children}
                    </div>
                </main>
            </div>

            {searchOpen && (
                <div className="fixed inset-0 z-50 flex items-start justify-center p-4 pt-20 sm:pt-24">
                    <button
                        type="button"
                        aria-label="Close search"
                        onClick={() => setSearchOpen(false)}
                        className="fixed inset-0 bg-slate-950/50 backdrop-blur-xs"
                    />
                    <div className="relative z-10 w-full max-w-xl overflow-hidden rounded-2xl border border-slate-200 bg-white shadow-2xl dark:border-slate-800 dark:bg-slate-900">
                        <div className="flex items-center gap-3 border-b border-slate-100 px-4 py-3.5 dark:border-slate-800">
                            <SearchIcon className="h-5 w-5 shrink-0 text-teal-600 dark:text-teal-400" />
                            <input
                                ref={searchInputRef}
                                value={searchQuery}
                                onChange={(e) => setSearchQuery(e.target.value)}
                                placeholder={t('Search anything...')}
                                className="w-full bg-transparent text-sm text-slate-900 placeholder:text-slate-400 focus:outline-none dark:text-white dark:placeholder:text-slate-500"
                            />
                            <button
                                type="button"
                                onClick={() => setSearchOpen(false)}
                                className="shrink-0 cursor-pointer rounded-lg border border-slate-200 px-2 py-0.5 text-[11px] font-medium text-slate-500 hover:bg-slate-100 dark:border-slate-700 dark:text-slate-400 dark:hover:bg-slate-800"
                            >
                                ESC
                            </button>
                        </div>

                        <div className="max-h-96 space-y-4 overflow-y-auto p-3">
                            {searching && (
                                <p className="px-3 py-4 text-center text-xs text-slate-400">
                                    {t('Searching...')}
                                </p>
                            )}

                            {!searching && hasRemoteResults && (
                                <div className="space-y-3">
                                    {renderSearchGroup('Invoices', results.invoices, InvoiceIcon)}
                                    {renderSearchGroup(
                                        'Customers',
                                        results.customers,
                                        CustomersIcon,
                                    )}
                                    {renderSearchGroup(
                                        'Products & Services',
                                        results.products,
                                        ProductsIcon,
                                    )}
                                    {renderSearchGroup('Payments', results.payments, PaymentsIcon)}
                                </div>
                            )}

                            {filteredPages.length > 0 && (
                                <div>
                                    <p className="mb-1.5 px-3 text-[11px] font-semibold tracking-wider text-slate-400 uppercase dark:text-slate-500">
                                        {t('Quick navigation')}
                                    </p>
                                    <div className="space-y-0.5">
                                        {filteredPages.map((item) => {
                                            const Icon = item.icon;
                                            return (
                                                <button
                                                    key={item.href}
                                                    type="button"
                                                    onClick={() => navigateFromSearch(item.href)}
                                                    className="flex w-full cursor-pointer items-center gap-2.5 rounded-xl px-3 py-2 text-start text-sm font-medium text-slate-700 transition-colors hover:bg-slate-100 dark:text-slate-300 dark:hover:bg-slate-800"
                                                >
                                                    <Icon className="h-4 w-4 text-slate-400" />
                                                    <span>{t(item.label)}</span>
                                                </button>
                                            );
                                        })}
                                    </div>
                                </div>
                            )}

                            {!searching &&
                                searchQuery.trim() &&
                                !hasRemoteResults &&
                                filteredPages.length === 0 && (
                                    <p className="px-3 py-6 text-center text-sm text-slate-500 dark:text-slate-400">
                                        {t('No results found.')}
                                    </p>
                                )}
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}
