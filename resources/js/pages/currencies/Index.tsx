import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Input,
    LinkButton,
    PageHeader,
    Select,
    SortableTh,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption } from '@/lib/types';

interface Filters {
    search: string;
    active: boolean | null;
    sort: string;
    dir: 'asc' | 'desc';
}

export default function CurrenciesIndex({
    currencies,
    filters,
}: {
    currencies: CurrencyOption[];
    filters: Filters;
}) {
    const { t } = useT();
    const [search, setSearch] = useState(filters.search);
    const [active, setActive] = useState(
        filters.active === null ? '' : String(filters.active),
    );

    const visit = (overrides: Record<string, string | undefined> = {}) => {
        router.get(
            '/currencies',
            {
                search: search || undefined,
                active: active || undefined,
                sort: filters.sort || undefined,
                dir: filters.dir || undefined,
                ...overrides,
            },
            { preserveState: true },
        );
    };

    const toggleSort = (col: string) => {
        const dir =
            filters.sort === col && filters.dir === 'asc' ? 'desc' : 'asc';
        visit({ sort: col, dir });
    };

    const applyFilters = (e: React.FormEvent) => {
        e.preventDefault();
        visit();
    };

    const setDefault = (id: number) => {
        router.post(`/currencies/${id}/default`, {}, { preserveScroll: true });
    };

    return (
        <AppShell>
            <Head title={t('Currencies')} />
            <PageHeader
                title={t('Currencies')}
                subtitle={t('Manage supported currencies and choose the default currency.')}
                actions={
                    <LinkButton href="/currencies/create">
                        + {t('Add currency')}
                    </LinkButton>
                }
            />

            <Card className="mb-6 p-4">
                <form
                    onSubmit={applyFilters}
                    className="grid gap-3 sm:grid-cols-[1fr_180px_auto]"
                >
                    <Input
                        placeholder={t('Search code, name, or symbol...')}
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <Select
                        value={active}
                        onChange={(e) => setActive(e.target.value)}
                    >
                        <option value="">{t('All statuses')}</option>
                        <option value="true">{t('Active')}</option>
                        <option value="false">{t('Inactive')}</option>
                    </Select>
                    <Button type="submit" variant="secondary">
                        {t('Filter')}
                    </Button>
                </form>
            </Card>

            <Card>
                {currencies.length === 0 ? (
                    <EmptyState message={t('No currencies found')} />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-100 bg-slate-50/70 text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:border-slate-800 dark:bg-slate-800/30 dark:text-slate-400">
                                <tr>
                                    <SortableTh
                                        label={t('Code')}
                                        column="code"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={toggleSort}
                                    />
                                    <SortableTh
                                        label={t('Name')}
                                        column="name"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={toggleSort}
                                    />
                                    <SortableTh
                                        label={t('Symbol')}
                                        column="symbol"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={toggleSort}
                                    />
                                    <SortableTh
                                        label={t('Decimals')}
                                        column="precision"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={toggleSort}
                                    />
                                    <th className="px-4 py-3 text-start">{t('Exchange rate')}</th>
                                    <th className="px-4 py-3 text-start">{t('Usage')}</th>
                                    <SortableTh
                                        label={t('Status')}
                                        column="active"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={toggleSort}
                                    />
                                    <th className="px-4 py-3 text-end" />
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {currencies.map((currency) => (
                                    <tr
                                        key={currency.id ?? currency.code}
                                        className="hover:bg-slate-50/80 dark:hover:bg-slate-800/40"
                                    >
                                        <td className="px-4 py-3 font-mono font-semibold text-slate-900 dark:text-white">
                                            {currency.code}
                                            {currency.is_default && (
                                                <span className="ms-2 inline-flex rounded-full bg-teal-100 px-2 py-0.5 text-[11px] font-semibold text-teal-800 dark:bg-teal-900/50 dark:text-teal-300">
                                                    {t('Default')}
                                                </span>
                                            )}
                                        </td>
                                        <td className="px-4 py-3 text-slate-700 dark:text-slate-300">
                                            {currency.name}
                                        </td>
                                        <td className="px-4 py-3 font-medium">
                                            {currency.symbol}
                                        </td>
                                        <td className="px-4 py-3 tabular-nums">
                                            {currency.precision}
                                        </td>
                                        <td className="px-4 py-3 font-mono text-xs tabular-nums text-slate-700 dark:text-slate-300">
                                            {currency.is_default
                                                ? '1'
                                                : (currency.exchange_rate ?? 1).toLocaleString('en-US', {
                                                      maximumFractionDigits: 6,
                                                  })}
                                        </td>
                                        <td className="px-4 py-3 text-xs text-slate-500 dark:text-slate-400">
                                            {currency.invoice_count ?? 0} {t('Invoices')} ·{' '}
                                            {currency.product_count ?? 0} {t('Products')}
                                        </td>
                                        <td className="px-4 py-3">
                                            <span
                                                className={`inline-flex rounded-full px-2 py-0.5 text-xs font-medium ${
                                                    currency.active
                                                        ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-900/40 dark:text-emerald-300'
                                                        : 'bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-400'
                                                }`}
                                            >
                                                {currency.active ? t('Active') : t('Inactive')}
                                            </span>
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            <div className="inline-flex items-center gap-3">
                                                {!currency.is_default && currency.id && (
                                                    <button
                                                        type="button"
                                                        onClick={() => setDefault(currency.id!)}
                                                        className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                                    >
                                                        {t('Set default')}
                                                    </button>
                                                )}
                                                {currency.id && (
                                                    <Link
                                                        href={`/currencies/${currency.id}/edit`}
                                                        className="text-sm font-medium text-slate-700 hover:text-teal-700 hover:underline dark:text-slate-300 dark:hover:text-teal-400"
                                                    >
                                                        {t('Edit')}
                                                    </Link>
                                                )}
                                            </div>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </Card>
        </AppShell>
    );
}
