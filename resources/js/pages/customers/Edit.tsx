import { Head, Link, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Field,
    Input,
    LinkButton,
    PageHeader,
    StatusBadge,
    Textarea,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CustomerOption } from '@/lib/types';

interface HistoryRow {
    id: number;
    number: string | null;
    issue_date: string;
    due_date: string | null;
    status: string;
    formatted_total: string;
    formatted_balance: string;
}

export default function CustomersEdit({
    customer,
    invoices,
    outstanding_formatted,
}: {
    customer: CustomerOption;
    invoices: HistoryRow[];
    outstanding_formatted: string;
}) {
    const { t } = useT();
    const form = useForm({
        name: customer.name,
        phone: customer.phone ?? '',
        email: customer.email ?? '',
        tax_id: customer.tax_id ?? '',
        address: customer.address ?? '',
        notes: customer.notes ?? '',
    });

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.put(`/customers/${customer.id}`);
    };

    return (
        <AppShell>
            <Head title={`${t('Edit customer')} — ${customer.name}`} />
            <PageHeader
                title={customer.name}
                subtitle={`${t('Outstanding balance')}: ${outstanding_formatted}`}
                actions={
                    <div className="flex flex-wrap items-center gap-2">
                        <LinkButton href={`/invoices/create?customer_id=${customer.id}`}>
                            + {t('New invoice')}
                        </LinkButton>
                        <LinkButton href="/customers" variant="secondary">
                            {t('Back')}
                        </LinkButton>
                    </div>
                }
            />

            <div className="grid gap-6">
                <Card className="p-6">
                    <form onSubmit={submit} className="space-y-4">
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={t('Name')} error={form.errors.name}>
                                <Input
                                    value={form.data.name}
                                    onChange={(e) => form.setData('name', e.target.value)}
                                    required
                                />
                            </Field>
                            <Field label={t('Tax ID')} error={form.errors.tax_id}>
                                <Input
                                    value={form.data.tax_id}
                                    onChange={(e) => form.setData('tax_id', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Phone')} error={form.errors.phone}>
                                <Input
                                    value={form.data.phone}
                                    onChange={(e) => form.setData('phone', e.target.value)}
                                />
                            </Field>
                            <Field label={t('Email')} error={form.errors.email}>
                                <Input
                                    type="email"
                                    value={form.data.email}
                                    onChange={(e) => form.setData('email', e.target.value)}
                                />
                            </Field>
                        </div>
                        <Field label={t('Address')} error={form.errors.address}>
                            <Textarea
                                value={form.data.address}
                                onChange={(e) => form.setData('address', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Notes')} error={form.errors.notes}>
                            <Textarea
                                value={form.data.notes}
                                onChange={(e) => form.setData('notes', e.target.value)}
                            />
                        </Field>
                        <div className="flex justify-end">
                            <Button type="submit" disabled={form.processing}>
                                {t('Save')}
                            </Button>
                        </div>
                    </form>
                </Card>

                <Card>
                    <div className="flex items-center justify-between border-b border-slate-200 px-5 py-4 dark:border-slate-800">
                        <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                            {t('Invoice history')}
                        </h2>
                        <LinkButton
                            href={`/invoices/create?customer_id=${customer.id}`}
                            variant="secondary"
                            className="px-3 py-1.5 text-xs"
                        >
                            + {t('New invoice')}
                        </LinkButton>
                    </div>
                    {invoices.length === 0 ? (
                        <EmptyState />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-start text-sm">
                                <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                    <tr>
                                        <th className="px-4 py-3 text-start font-medium">{t('Number')}</th>
                                        <th className="px-4 py-3 text-start font-medium">{t('Issue date')}</th>
                                        <th className="px-4 py-3 text-start font-medium">{t('Status')}</th>
                                        <th className="px-4 py-3 text-end font-medium">{t('Total')}</th>
                                        <th className="px-4 py-3 text-end font-medium">{t('Balance')}</th>
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                    {invoices.map((invoice) => (
                                        <tr key={invoice.id}>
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
                                            <td className="px-4 py-3 tabular-nums">
                                                {invoice.issue_date}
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
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </Card>
            </div>
        </AppShell>
    );
}
