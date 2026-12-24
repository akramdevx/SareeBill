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
    Select,
    SortableTh,
    StatusBadge,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CustomerOption, Paginator } from '@/lib/types';

interface InvoiceListRow {
    id: number;
    number: string | null;
    customer_id: number | null;
    customer_name: string;
    issue_date: string;
    due_date: string | null;
    status: string;
    formatted_total: string;
    formatted_balance: string;
}

export default function InvoicesIndex({
    invoices,
    customers,
    filters,
}: {
    invoices: Paginator<InvoiceListRow>;
    customers: CustomerOption[];
    filters: {
        status: string;
        customer_id: number | null;
        search: string;
        sort: string;
        dir: string;
    };
}) {
    const { t } = useT();
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? '');
    const [customerId, setCustomerId] = useState(
        filters.customer_id ? String(filters.customer_id) : '',
    );

    const navigate = (overrides: Record<string, string | undefined> = {}) => {
        const params: Record<string, string> = {};
        const nextSearch = overrides.search ?? search;
        const nextStatus = overrides.status ?? status;
        const nextCustomer = overrides.customer_id ?? customerId;
        const nextSort = overrides.sort ?? filters.sort;
        const nextDir = overrides.dir ?? filters.dir;
        if (nextSearch) params.search = nextSearch;
        if (nextStatus) params.status = nextStatus;
        if (nextCustomer) params.customer_id = nextCustomer;
        if (nextSort) params.sort = nextSort;
        if (nextDir) params.dir = nextDir;
        router.get('/invoices', params, { preserveState: true, preserveScroll: true, replace: true });
    };

    const apply = (e: React.FormEvent) => {
        e.preventDefault();
        navigate();
    };

    const handleSort = (column: string) => {
        const nextDir = filters.sort === column && filters.dir === 'asc' ? 'desc' : 'asc';
        navigate({ sort: column, dir: nextDir });
    };

    const clear = () => {
        setSearch('');
        setStatus('');
        setCustomerId('');
        router.get('/invoices');
    };

    return (
        <AppShell>
            <Head title={t('Invoices')} />
            <PageHeader
                title={t('Invoices')}
                actions={
                    <LinkButton href="/invoices/create">+ {t('New invoice')}</LinkButton>
                }
            />

            <Card className="mb-5 p-4">
                <form onSubmit={apply} className="grid gap-3 sm:grid-cols-4">
                    <Input
                        placeholder={t('Search')}
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <Select value={status} onChange={(e) => setStatus(e.target.value)}>
                        <option value="">{t('All')}</option>
                        <option value="draft">{t('Draft')}</option>
                        <option value="unpaid">{t('Unpaid')}</option>
                        <option value="partial">{t('Partial')}</option>
                        <option value="paid">{t('Paid')}</option>
                        <option value="overdue">{t('Overdue')}</option>
                        <option value="cancelled">{t('Cancelled')}</option>
                    </Select>
                    <Select value={customerId} onChange={(e) => setCustomerId(e.target.value)}>
                        <option value="">{t('Customer')}: {t('All')}</option>
                        {customers.map((customer) => (
                            <option key={customer.id} value={customer.id}>
                                {customer.name}
                            </option>
                        ))}
                    </Select>
                    <div className="flex gap-2">
                        <Button type="submit" className="flex-1">
                            {t('Filter')}
                        </Button>
                        <Button type="button" variant="secondary" onClick={clear}>
                            {t('Clear')}
                        </Button>
                    </div>
                </form>
            </Card>

            <Card>
                {invoices.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800 dark:text-slate-400">
                                <tr>
                                    <SortableTh
                                        label={t('Number')}
                                        column="number"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <th className="px-4 py-3 text-start font-medium">{t('Customer')}</th>
                                    <SortableTh
                                        label={t('Issue date')}
                                        column="issue_date"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Due date')}
                                        column="due_date"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <th className="px-4 py-3 text-start font-medium">{t('Status')}</th>
                                    <SortableTh
                                        label={t('Total')}
                                        column="total"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                        align="end"
                                    />
                                    <th className="px-4 py-3 text-end font-medium">{t('Balance')}</th>
                                    <th className="px-4 py-3 text-end font-medium">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {invoices.data.map((invoice) => (
                                    <tr
                                        key={invoice.id}
                                        className="hover:bg-slate-50 dark:hover:bg-slate-800/50"
                                    >
                                        <td className="px-4 py-3 font-medium">
                                            <Link
                                                href={
                                                    invoice.status === 'draft'
                                                        ? `/invoices/${invoice.id}/edit`
                                                        : `/invoices/${invoice.id}`
                                                }
                                                className="text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {invoice.number ?? `#${invoice.id}`}
                                            </Link>
                                        </td>
                                        <td className="px-4 py-3">{invoice.customer_name}</td>
                                        <td className="px-4 py-3 tabular-nums">
                                            {invoice.issue_date}
                                        </td>
                                        <td className="px-4 py-3 tabular-nums text-slate-500">
                                            {invoice.due_date ?? '—'}
                                        </td>
                                        <td className="px-4 py-3">
                                            <StatusBadge status={invoice.status} />
                                        </td>
                                        <td className="px-4 py-3 text-end tabular-nums">
                                            {invoice.formatted_total}
                                        </td>
                                        <td className="px-4 py-3 text-end font-medium tabular-nums">
                                            {invoice.formatted_balance}
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            <Link
                                                href={
                                                    invoice.status === 'draft'
                                                        ? `/invoices/${invoice.id}/edit`
                                                        : `/invoices/${invoice.id}`
                                                }
                                                className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {invoice.status === 'draft'
                                                    ? t('Edit')
                                                    : t('View')}
                                            </Link>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
                <Pagination paginator={invoices} />
            </Card>
        </AppShell>
    );
}
