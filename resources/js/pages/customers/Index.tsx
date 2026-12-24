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
    Pagination,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Paginator } from '@/lib/types';

interface CustomerRow {
    id: number;
    name: string;
    phone: string | null;
    email: string | null;
    tax_id: string | null;
    outstanding_formatted: string;
}

export default function CustomersIndex({
    customers,
    filters,
}: {
    customers: Paginator<CustomerRow>;
    filters: { search: string };
}) {
    const { t } = useT();
    const [search, setSearch] = useState(filters.search ?? '');

    const apply = (e: React.FormEvent) => {
        e.preventDefault();
        router.get('/customers', search ? { search } : {}, { preserveState: true });
    };

    return (
        <AppShell>
            <Head title={t('Customers')} />
            <PageHeader
                title={t('Customers')}
                actions={
                    <LinkButton href="/customers/create">+ {t('New customer')}</LinkButton>
                }
            />

            <Card className="mb-5 p-4">
                <form onSubmit={apply} className="flex gap-2">
                    <Input
                        placeholder={t('Search')}
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <Button type="submit">{t('Filter')}</Button>
                    <Button
                        type="button"
                        variant="secondary"
                        onClick={() => {
                            setSearch('');
                            router.get('/customers');
                        }}
                    >
                        {t('Clear')}
                    </Button>
                </form>
            </Card>

            <Card>
                {customers.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800 dark:text-slate-400">
                                <tr>
                                    <th className="px-4 py-3 text-start font-medium">{t('Name')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Phone')}</th>
                                    <th className="px-4 py-3 text-start font-medium">{t('Email')}</th>
                                    <th className="px-4 py-3 text-end font-medium">
                                        {t('Outstanding balance')}
                                    </th>
                                    <th className="px-4 py-3 text-end font-medium">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {customers.data.map((customer) => (
                                    <tr
                                        key={customer.id}
                                        className="hover:bg-slate-50 dark:hover:bg-slate-800/50"
                                    >
                                        <td className="px-4 py-3 font-medium">
                                            <Link
                                                href={`/customers/${customer.id}/edit`}
                                                className="text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {customer.name}
                                            </Link>
                                        </td>
                                        <td className="px-4 py-3 text-slate-600 dark:text-slate-400">
                                            {customer.phone ?? '—'}
                                        </td>
                                        <td className="px-4 py-3 text-slate-600 dark:text-slate-400">
                                            {customer.email ?? '—'}
                                        </td>
                                        <td className="px-4 py-3 text-end font-medium tabular-nums">
                                            {customer.outstanding_formatted}
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            <Link
                                                href={`/customers/${customer.id}/edit`}
                                                className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {t('Edit')}
                                            </Link>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
                <Pagination paginator={customers} />
            </Card>
        </AppShell>
    );
}
