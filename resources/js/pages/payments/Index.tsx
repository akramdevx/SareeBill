import { Head, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Field,
    Input,
    Modal,
    PageHeader,
    Pagination,
    Select,
    SortableTh,
    StatusBadge,
    Textarea,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Paginator } from '@/lib/types';

interface PaymentRow {
    id: number;
    invoice_id: number;
    invoice_number: string | null;
    amount_formatted: string;
    date: string;
    method: string;
    reference: string | null;
    reversed_at: string | null;
    reverse_reason: string | null;
}

export default function PaymentsIndex({
    payments,
    filters,
}: {
    payments: Paginator<PaymentRow>;
    filters: { search: string; method: string; reversed: boolean | null; sort: string; dir: string };
}) {
    const { t } = useT();
    const [search, setSearch] = useState(filters.search ?? '');
    const [method, setMethod] = useState(filters.method ?? '');
    const [reversed, setReversed] = useState(
        filters.reversed === true ? 'true' : filters.reversed === false ? 'false' : '',
    );
    const [reverseId, setReverseId] = useState<number | null>(null);
    const reverseForm = useForm({ reason: '' });

    const navigate = (overrides: Record<string, string | undefined> = {}) => {
        const params: Record<string, string> = {};
        const nextSearch = overrides.search ?? search;
        const nextMethod = overrides.method ?? method;
        const nextReversed = overrides.reversed ?? reversed;
        const nextSort = overrides.sort ?? filters.sort;
        const nextDir = overrides.dir ?? filters.dir;
        if (nextSearch) params.search = nextSearch;
        if (nextMethod) params.method = nextMethod;
        if (nextReversed) params.reversed = nextReversed;
        if (nextSort) params.sort = nextSort;
        if (nextDir) params.dir = nextDir;
        router.get('/payments', params, { preserveState: true, preserveScroll: true, replace: true });
    };

    const apply = (e: React.FormEvent) => {
        e.preventDefault();
        navigate();
    };

    const handleSort = (column: string) => {
        const nextDir = filters.sort === column && filters.dir === 'asc' ? 'desc' : 'asc';
        navigate({ sort: column, dir: nextDir });
    };

    const submitReverse = (e: React.FormEvent) => {
        e.preventDefault();
        if (!reverseId) return;
        reverseForm.post(`/payments/${reverseId}/reverse`, {
            onSuccess: () => {
                setReverseId(null);
                reverseForm.reset();
            },
        });
    };

    const methodText = (value: string) => {
        if (value === 'cash') return t('Cash');
        if (value === 'card') return t('Card');
        if (value === 'bank') return t('Bank transfer');
        return t('Other');
    };

    return (
        <AppShell>
            <Head title={t('Payments')} />
            <PageHeader title={t('Payments')} />

            <Card className="mb-5 p-4">
                <form onSubmit={apply} className="grid gap-3 sm:grid-cols-4">
                    <Input
                        placeholder={t('Search')}
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <Select value={method} onChange={(e) => setMethod(e.target.value)}>
                        <option value="">{t('Method')}: {t('All')}</option>
                        <option value="cash">{t('Cash')}</option>
                        <option value="card">{t('Card')}</option>
                        <option value="bank">{t('Bank transfer')}</option>
                        <option value="other">{t('Other')}</option>
                    </Select>
                    <Select value={reversed} onChange={(e) => setReversed(e.target.value)}>
                        <option value="">{t('Status')}: {t('All')}</option>
                        <option value="false">{t('Paid')}</option>
                        <option value="true">{t('Reversed')}</option>
                    </Select>
                    <div className="flex gap-2">
                        <Button type="submit" className="flex-1">
                            {t('Filter')}
                        </Button>
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={() => {
                                setSearch('');
                                setMethod('');
                                setReversed('');
                                router.get('/payments');
                            }}
                        >
                            {t('Clear')}
                        </Button>
                    </div>
                </form>
            </Card>

            <Card>
                {payments.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                <tr>
                                    <th className="px-4 py-3 text-start font-medium">{t('Invoice')}</th>
                                    <SortableTh
                                        label={t('Date')}
                                        column="date"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Method')}
                                        column="method"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Reference')}
                                        column="reference"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Amount')}
                                        column="amount"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                        align="end"
                                    />
                                    <th className="px-4 py-3 text-start font-medium">{t('Status')}</th>
                                    <th className="px-4 py-3 text-end font-medium">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {payments.data.map((payment) => (
                                    <tr key={payment.id}>
                                        <td className="px-4 py-3 font-medium">
                                            <Link
                                                href={`/invoices/${payment.invoice_id}`}
                                                className="text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {payment.invoice_number ?? `#${payment.invoice_id}`}
                                            </Link>
                                        </td>
                                        <td className="px-4 py-3 tabular-nums">{payment.date}</td>
                                        <td className="px-4 py-3">{methodText(payment.method)}</td>
                                        <td className="px-4 py-3 text-slate-500">
                                            {payment.reference ?? '—'}
                                        </td>
                                        <td className="px-4 py-3 text-end font-medium tabular-nums">
                                            {payment.amount_formatted}
                                        </td>
                                        <td className="px-4 py-3">
                                            <StatusBadge
                                                status={payment.reversed_at ? 'reversed' : 'paid'}
                                            />
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            {payment.reversed_at ? (
                                                <span className="text-xs text-slate-500">
                                                    {payment.reverse_reason}
                                                </span>
                                            ) : (
                                                <button
                                                    type="button"
                                                    onClick={() => setReverseId(payment.id)}
                                                    className="text-xs font-medium text-rose-600 hover:underline dark:text-rose-400"
                                                >
                                                    {t('Reverse')}
                                                </button>
                                            )}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
                <Pagination paginator={payments} />
            </Card>

            <Modal
                open={reverseId !== null}
                title={t('Reverse payment')}
                onClose={() => setReverseId(null)}
            >
                <form onSubmit={submitReverse} className="space-y-4">
                    <Field label={t('Reversal reason')} error={reverseForm.errors.reason}>
                        <Textarea
                            value={reverseForm.data.reason}
                            onChange={(e) => reverseForm.setData('reason', e.target.value)}
                            required
                        />
                    </Field>
                    <div className="flex justify-end gap-2">
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={() => setReverseId(null)}
                        >
                            {t('Cancel')}
                        </Button>
                        <Button type="submit" variant="danger" disabled={reverseForm.processing}>
                            {t('Confirm')}
                        </Button>
                    </div>
                </form>
            </Modal>
        </AppShell>
    );
}
