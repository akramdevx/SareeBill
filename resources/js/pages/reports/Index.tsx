import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Field,
    Input,
    PageHeader,
    Pagination,
    Select,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption, Paginator } from '@/lib/types';

interface CurrencyTotal {
    currency: string;
    count: number;
    total_formatted: string;
    balance_formatted: string;
}

interface ReportTotals {
    by_currency: CurrencyTotal[];
    converted: CurrencyTotal | null;
}

export default function ReportsIndex({
    title,
    headings,
    rows,
    totals,
    types,
    currencies = [],
    filters,
}: {
    title: string;
    headings: string[];
    rows: Paginator<string[]>;
    totals?: ReportTotals;
    types: Array<{ value: string; label: string }>;
    currencies?: CurrencyOption[];
    filters: { type: string; from: string | null; to: string | null; currency?: string };
}) {
    const { t } = useT();
    const [type, setType] = useState(filters.type ?? 'sales');
    const [from, setFrom] = useState(filters.from ?? '');
    const [to, setTo] = useState(filters.to ?? '');
    const [currency, setCurrency] = useState(filters.currency ?? '');

    const queryString = new URLSearchParams({
        type,
        ...(from ? { from } : {}),
        ...(to ? { to } : {}),
        ...(currency ? { currency } : {}),
    }).toString();

    const apply = (e: React.FormEvent) => {
        e.preventDefault();
        router.get('/reports', {
            type,
            ...(from ? { from } : {}),
            ...(to ? { to } : {}),
            ...(currency ? { currency } : {}),
        });
    };

    return (
        <AppShell>
            <Head title={title || t('Reports')} />
            <PageHeader
                title={title || t('Reports')}
                actions={
                    <a
                        href={`/reports.csv?${queryString}`}
                        className="inline-flex items-center rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                        {t('Download CSV')}
                    </a>
                }
            />

            <Card className="mb-5 p-4">
                <form onSubmit={apply} className="grid gap-3 sm:grid-cols-5 sm:items-end">
                    <Field label={t('Report type')}>
                        <Select value={type} onChange={(e) => setType(e.target.value)}>
                            {types.map((item) => (
                                <option key={item.value} value={item.value}>
                                    {item.label}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label={t('Currency')}>
                        <Select value={currency} onChange={(e) => setCurrency(e.target.value)}>
                            <option value="">{t('All currencies')}</option>
                            {currencies.map((c) => (
                                <option key={c.code} value={c.code}>
                                    {c.code} — {c.symbol}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label={t('From')}>
                        <Input
                            type="date"
                            value={from}
                            onChange={(e) => setFrom(e.target.value)}
                        />
                    </Field>
                    <Field label={t('To')}>
                        <Input type="date" value={to} onChange={(e) => setTo(e.target.value)} />
                    </Field>
                    <Button type="submit">{t('Filter')}</Button>
                </form>
            </Card>

            {totals && totals.by_currency.length > 0 && (
                <div className="mb-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                    {totals.by_currency.map((item) => (
                        <Card key={item.currency} className="p-4">
                            <div className="flex items-center justify-between text-xs font-medium text-slate-500 dark:text-slate-400">
                                <span>
                                    {t('Total')} ({item.currency})
                                </span>
                                <span className="tabular-nums">{item.count}</span>
                            </div>
                            {filters.type !== 'balances' && (
                                <p className="mt-1.5 text-lg font-bold text-slate-900 tabular-nums dark:text-white">
                                    {item.total_formatted}
                                </p>
                            )}
                            {filters.type !== 'payments' && (
                                <p
                                    className={`mt-1 text-xs tabular-nums ${
                                        filters.type === 'balances'
                                            ? 'text-lg font-bold text-slate-900 dark:text-white'
                                            : 'text-slate-500 dark:text-slate-400'
                                    }`}
                                >
                                    {filters.type === 'balances' ? '' : `${t('Balance')}: `}
                                    {item.balance_formatted}
                                </p>
                            )}
                        </Card>
                    ))}
                    {totals.converted && (
                        <Card className="border-teal-200/80 bg-teal-50/50 p-4 dark:border-teal-900/60 dark:bg-teal-950/30">
                            <div className="flex items-center justify-between text-xs font-semibold text-teal-700 dark:text-teal-300">
                                <span>
                                    {t('Converted total')} ({totals.converted.currency})
                                </span>
                                <span className="tabular-nums">{totals.converted.count}</span>
                            </div>
                            {filters.type !== 'balances' && (
                                <p className="mt-1.5 text-lg font-bold text-teal-900 tabular-nums dark:text-teal-100">
                                    {totals.converted.total_formatted}
                                </p>
                            )}
                            {filters.type !== 'payments' && (
                                <p
                                    className={`mt-1 text-xs tabular-nums ${
                                        filters.type === 'balances'
                                            ? 'text-lg font-bold text-teal-900 dark:text-teal-100'
                                            : 'text-teal-700/80 dark:text-teal-300/80'
                                    }`}
                                >
                                    {filters.type === 'balances' ? '' : `${t('Balance')}: `}
                                    {totals.converted.balance_formatted}
                                </p>
                            )}
                        </Card>
                    )}
                </div>
            )}

            <Card>
                {rows.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                <tr>
                                    {headings.map((heading, index) => (
                                        <th
                                            key={index}
                                            className="px-4 py-3 text-start font-medium"
                                        >
                                            {heading}
                                        </th>
                                    ))}
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {rows.data.map((cells, rowIndex) => (
                                    <tr key={rowIndex}>
                                        {cells.map((cell, cellIndex) => (
                                            <td
                                                key={cellIndex}
                                                className="px-4 py-3 tabular-nums"
                                            >
                                                {cell}
                                            </td>
                                        ))}
                                    </tr>
                                ))}
                            </tbody>
                            {totals && totals.by_currency.length === 1 && (
                                <tfoot className="border-t-2 border-slate-200 bg-slate-50/70 text-sm font-bold text-slate-900 dark:border-slate-700 dark:bg-slate-800/40 dark:text-white">
                                    <tr>
                                        {filters.type === 'balances' ? (
                                            <>
                                                <td className="px-4 py-3" colSpan={2}>
                                                    {t('Total')} ({totals.by_currency[0].count})
                                                </td>
                                                <td className="px-4 py-3 tabular-nums">
                                                    {totals.by_currency[0].balance_formatted}
                                                </td>
                                            </>
                                        ) : filters.type === 'payments' ? (
                                            <>
                                                <td className="px-4 py-3" colSpan={4}>
                                                    {t('Total')} ({totals.by_currency[0].count})
                                                </td>
                                                <td className="px-4 py-3 tabular-nums">
                                                    {totals.by_currency[0].total_formatted}
                                                </td>
                                                <td className="px-4 py-3" />
                                            </>
                                        ) : (
                                            <>
                                                <td className="px-4 py-3" colSpan={4}>
                                                    {t('Total')} ({totals.by_currency[0].count})
                                                </td>
                                                <td className="px-4 py-3 tabular-nums">
                                                    {totals.by_currency[0].total_formatted}
                                                </td>
                                                <td className="px-4 py-3 tabular-nums">
                                                    {totals.by_currency[0].balance_formatted}
                                                </td>
                                                <td className="px-4 py-3" />
                                                <td className="px-4 py-3 tabular-nums text-teal-700 dark:text-teal-300">
                                                    {totals.converted
                                                        ? totals.converted.total_formatted
                                                        : totals.by_currency[0].total_formatted}
                                                </td>
                                            </>
                                        )}
                                    </tr>
                                </tfoot>
                            )}
                        </table>
                    </div>
                )}
                <Pagination paginator={rows} />
            </Card>
        </AppShell>
    );
}
