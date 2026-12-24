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

export default function ReportsIndex({
    title,
    headings,
    rows,
    types,
    currencies = [],
    filters,
}: {
    title: string;
    headings: string[];
    rows: Paginator<string[]>;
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
                        </table>
                    </div>
                )}
                <Pagination paginator={rows} />
            </Card>
        </AppShell>
    );
}
