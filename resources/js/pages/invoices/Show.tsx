import { Head, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    Field,
    Input,
    LinkButton,
    Modal,
    PageHeader,
    Select,
    StatusBadge,
    Textarea,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption } from '@/lib/types';

interface Party {
    name: string;
    address?: string | null;
    phone?: string | null;
    email?: string | null;
    tax_id?: string | null;
}

interface InvoiceDetail {
    id: number;
    number: string | null;
    status: string;
    currency: string;
    seller: Party;
    buyer: Party | null;
    issue_date: string;
    due_date: string | null;
    subtotal_formatted: string;
    discount: number;
    discount_formatted: string;
    tax_rate: string;
    tax: number;
    tax_formatted: string;
    total_formatted: string;
    paid: number;
    paid_formatted: string;
    balance: number;
    balance_decimal: string;
    balance_formatted: string;
    notes: string | null;
    terms: string | null;
    cancelled_at: string | null;
    cancel_reason: string | null;
    items: Array<{
        id: number;
        description: string;
        unit: string | null;
        quantity: string;
        price: string;
        amount_formatted: string;
    }>;
    payments: Array<{
        id: number;
        amount_formatted: string;
        date: string;
        method: string;
        reference: string | null;
        reversed_at: string | null;
        reverse_reason: string | null;
    }>;
}

export default function InvoicesShow({
    invoice,
    currencies = [],
    payment_token,
    today,
}: {
    invoice: InvoiceDetail;
    currencies?: CurrencyOption[];
    payment_token: string;
    today: string;
}) {
    const { t } = useT();
    const [payOpen, setPayOpen] = useState(false);
    const [cancelOpen, setCancelOpen] = useState(false);
    const [reversePaymentId, setReversePaymentId] = useState<number | null>(null);

    const payForm = useForm({
        token: payment_token,
        amount: invoice.balance_decimal,
        currency: invoice.currency,
        exchange_rate: '1',
        date: today,
        method: 'cash',
        reference: '',
        notes: '',
    });

    const isCrossCurrency = payForm.data.currency !== invoice.currency;
    const invCur = currencies.find((c) => c.code === invoice.currency);
    const handlePayCurrencyChange = (nextCode: string) => {
        const payCur = currencies.find((c) => c.code === nextCode);
        if (nextCode === invoice.currency) {
            payForm.setData((prev) => ({
                ...prev,
                currency: nextCode,
                exchange_rate: '1',
                amount: invoice.balance_decimal,
            }));
            return;
        }
        const invRate = invCur?.exchange_rate ?? 1;
        const payRate = payCur?.exchange_rate ?? 1;
        const rate = invRate > 0 ? payRate / invRate : 1;
        const suggested =
            rate > 0 ? Number.parseFloat(invoice.balance_decimal) / rate : 0;
        payForm.setData((prev) => ({
            ...prev,
            currency: nextCode,
            exchange_rate: rate.toFixed(6).replace(/\.?0+$/, ''),
            amount: suggested.toFixed(payCur?.precision ?? 2),
        }));
    };

    const settledPreview = isCrossCurrency
        ? Number.parseFloat(payForm.data.amount || '0') *
          Number.parseFloat(payForm.data.exchange_rate || '0')
        : Number.parseFloat(payForm.data.amount || '0');

    const cancelForm = useForm({ reason: '' });
    const reverseForm = useForm({ reason: '' });

    const submitPay = (e: React.FormEvent) => {
        e.preventDefault();
        payForm.transform((data) => ({
            ...data,
            exchange_rate: isCrossCurrency
                ? Number.parseFloat(data.exchange_rate) || 1
                : 1,
        }));
        payForm.post(`/invoices/${invoice.id}/payments`, {
            onSuccess: () => setPayOpen(false),
        });
    };

    const submitCancel = (e: React.FormEvent) => {
        e.preventDefault();
        cancelForm.post(`/invoices/${invoice.id}/cancel`, {
            onSuccess: () => setCancelOpen(false),
        });
    };

    const submitReverse = (e: React.FormEvent) => {
        e.preventDefault();
        if (!reversePaymentId) return;
        reverseForm.post(`/payments/${reversePaymentId}/reverse`, {
            onSuccess: () => {
                setReversePaymentId(null);
                reverseForm.reset();
            },
        });
    };

    const canPay = invoice.number && !invoice.cancelled_at && invoice.balance > 0;
    const canCancel = invoice.number && !invoice.cancelled_at && invoice.paid === 0;

    return (
        <AppShell>
            <Head title={`${t('Invoice')} ${invoice.number ?? `#${invoice.id}`}`} />
            <PageHeader
                title={`${t('Invoice')} ${invoice.number ?? `#${invoice.id}`}`}
                subtitle={`${t('Issue date')}: ${invoice.issue_date}`}
                actions={
                    <>
                        <StatusBadge status={invoice.status} />
                        <a
                            href={`/invoices/${invoice.id}/preview`}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                        >
                            {t('Preview')}
                        </a>
                        <a
                            href={`/invoices/${invoice.id}/pdf`}
                            className="inline-flex items-center rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                        >
                            {t('Download PDF')}
                        </a>
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={() => router.post(`/invoices/${invoice.id}/duplicate`)}
                        >
                            {t('Duplicate')}
                        </Button>
                        {canPay && (
                            <Button type="button" onClick={() => setPayOpen(true)}>
                                {t('Record payment')}
                            </Button>
                        )}
                        {canCancel && (
                            <Button
                                type="button"
                                variant="danger"
                                onClick={() => setCancelOpen(true)}
                            >
                                {t('Cancel invoice')}
                            </Button>
                        )}
                        <LinkButton href="/invoices" variant="secondary">
                            {t('Back')}
                        </LinkButton>
                    </>
                }
            />

            {invoice.cancelled_at && (
                <div className="mb-6 rounded-lg border border-rose-200 bg-rose-50 px-4 py-3 text-sm text-rose-800 dark:border-rose-800 dark:bg-rose-950/60 dark:text-rose-200">
                    <strong>{t('Cancelled')}:</strong> {invoice.cancel_reason}
                </div>
            )}

            <div className="grid gap-6 lg:grid-cols-3">
                <Card className="p-6 lg:col-span-2">
                    <div className="mb-6 grid gap-6 border-b border-slate-200 pb-6 sm:grid-cols-2 dark:border-slate-800">
                        <div>
                            <p className="text-xs font-semibold tracking-wider text-slate-400 uppercase">
                                {t('Seller')}
                            </p>
                            <p className="mt-1 font-semibold text-slate-900 dark:text-white">
                                {invoice.seller.name}
                            </p>
                            {invoice.seller.address && (
                                <p className="text-sm text-slate-500">{invoice.seller.address}</p>
                            )}
                            {invoice.seller.email && (
                                <p className="text-sm text-slate-500">{invoice.seller.email}</p>
                            )}
                            {invoice.seller.tax_id && (
                                <p className="text-sm text-slate-500">
                                    {t('Tax ID')}: {invoice.seller.tax_id}
                                </p>
                            )}
                        </div>
                        <div>
                            <p className="text-xs font-semibold tracking-wider text-slate-400 uppercase">
                                {t('Bill to')}
                            </p>
                            <p className="mt-1 font-semibold text-slate-900 dark:text-white">
                                {invoice.buyer?.name ?? t('Walk-in customer')}
                            </p>
                            {invoice.buyer?.address && (
                                <p className="text-sm text-slate-500">{invoice.buyer.address}</p>
                            )}
                            {invoice.buyer?.email && (
                                <p className="text-sm text-slate-500">{invoice.buyer.email}</p>
                            )}
                            {invoice.due_date && (
                                <p className="mt-2 text-xs text-slate-500">
                                    {t('Due date')}: {invoice.due_date}
                                </p>
                            )}
                        </div>
                    </div>

                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                <tr>
                                    <th className="py-2 text-start font-medium">
                                        {t('Description')}
                                    </th>
                                    <th className="py-2 text-end font-medium">{t('Quantity')}</th>
                                    <th className="py-2 text-end font-medium">{t('Price')}</th>
                                    <th className="py-2 text-end font-medium">{t('Amount')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {invoice.items.map((item) => (
                                    <tr key={item.id}>
                                        <td className="py-3">{item.description}</td>
                                        <td className="py-3 text-end tabular-nums">
                                            {item.quantity} {item.unit ?? ''}
                                        </td>
                                        <td className="py-3 text-end tabular-nums">{item.price}</td>
                                        <td className="py-3 text-end font-medium tabular-nums">
                                            {item.amount_formatted}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>

                    <div className="ms-auto mt-6 max-w-xs space-y-2 text-sm">
                        <div className="flex justify-between">
                            <span className="text-slate-500">{t('Subtotal')}</span>
                            <span className="tabular-nums">{invoice.subtotal_formatted}</span>
                        </div>
                        {invoice.discount > 0 && (
                            <div className="flex justify-between">
                                <span className="text-slate-500">{t('Discount')}</span>
                                <span className="text-rose-600 tabular-nums">
                                    -{invoice.discount_formatted}
                                </span>
                            </div>
                        )}
                        {invoice.tax > 0 && (
                            <div className="flex justify-between">
                                <span className="text-slate-500">
                                    {t('Tax')} ({invoice.tax_rate}%)
                                </span>
                                <span className="tabular-nums">{invoice.tax_formatted}</span>
                            </div>
                        )}
                        <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-semibold dark:border-slate-800">
                            <span>{t('Total')}</span>
                            <span className="tabular-nums">{invoice.total_formatted}</span>
                        </div>
                        <div className="flex justify-between">
                            <span className="text-slate-500">{t('Paid')}</span>
                            <span className="tabular-nums text-emerald-700 dark:text-emerald-400">
                                {invoice.paid_formatted}
                            </span>
                        </div>
                        <div className="flex justify-between font-semibold">
                            <span>{t('Balance')}</span>
                            <span className="tabular-nums">{invoice.balance_formatted}</span>
                        </div>
                    </div>

                    {(invoice.terms || invoice.notes) && (
                        <div className="mt-6 space-y-3 border-t border-slate-200 pt-6 text-sm dark:border-slate-800">
                            {invoice.terms && (
                                <div>
                                    <p className="font-medium text-slate-900 dark:text-white">
                                        {t('Terms')}
                                    </p>
                                    <p className="whitespace-pre-line text-slate-600 dark:text-slate-400">
                                        {invoice.terms}
                                    </p>
                                </div>
                            )}
                            {invoice.notes && (
                                <div>
                                    <p className="font-medium text-slate-900 dark:text-white">
                                        {t('Notes')}
                                    </p>
                                    <p className="whitespace-pre-line text-slate-600 dark:text-slate-400">
                                        {invoice.notes}
                                    </p>
                                </div>
                            )}
                        </div>
                    )}
                </Card>

                <Card className="p-6">
                    <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                        {t('Payments')}
                    </h2>
                    {invoice.payments.length === 0 ? (
                        <p className="text-sm text-slate-500 dark:text-slate-400">
                            {t('No records found.')}
                        </p>
                    ) : (
                        <div className="space-y-3">
                            {invoice.payments.map((payment) => (
                                <div
                                    key={payment.id}
                                    className="rounded-lg border border-slate-200 p-3 text-sm dark:border-slate-800"
                                >
                                    <div className="flex items-center justify-between gap-2">
                                        <span className="font-semibold tabular-nums">
                                            {payment.amount_formatted}
                                        </span>
                                        <StatusBadge
                                            status={payment.reversed_at ? 'reversed' : 'paid'}
                                        />
                                    </div>
                                    <p className="mt-1 text-xs text-slate-500">
                                        {payment.date} · {t(methodLabel(payment.method))}
                                    </p>
                                    {payment.reference && (
                                        <p className="text-xs text-slate-500">
                                            {t('Reference')}: {payment.reference}
                                        </p>
                                    )}
                                    {payment.reversed_at ? (
                                        <p className="mt-1 text-xs text-rose-600 dark:text-rose-400">
                                            {payment.reverse_reason}
                                        </p>
                                    ) : (
                                        <button
                                            type="button"
                                            onClick={() => setReversePaymentId(payment.id)}
                                            className="mt-2 text-xs font-medium text-rose-600 hover:underline dark:text-rose-400"
                                        >
                                            {t('Reverse payment')}
                                        </button>
                                    )}
                                </div>
                            ))}
                        </div>
                    )}
                </Card>
            </div>

            <Modal open={payOpen} title={t('Record payment')} onClose={() => setPayOpen(false)}>
                <form onSubmit={submitPay} className="space-y-4">
                    {currencies.length > 1 && (
                        <Field label={t('Payment currency')} error={payForm.errors.currency}>
                            <Select
                                value={payForm.data.currency}
                                onChange={(e) => handlePayCurrencyChange(e.target.value)}
                            >
                                {currencies.map((c) => (
                                    <option key={c.code} value={c.code}>
                                        {c.code} — {c.symbol}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    )}
                    <Field
                        label={`${t('Amount')} (${payForm.data.currency})`}
                        error={payForm.errors.amount}
                    >
                        <Input
                            inputMode="decimal"
                            value={payForm.data.amount}
                            onChange={(e) => payForm.setData('amount', e.target.value)}
                            required
                        />
                    </Field>
                    {isCrossCurrency && (
                        <div className="space-y-2 rounded-lg border border-teal-200 bg-teal-50/60 p-3 dark:border-teal-900 dark:bg-teal-950/40">
                            <Field
                                label={`${t('Exchange rate')} (1 ${payForm.data.currency} = ? ${invoice.currency})`}
                                error={payForm.errors.exchange_rate}
                            >
                                <Input
                                    type="number"
                                    step="any"
                                    min="0.000001"
                                    inputMode="decimal"
                                    value={payForm.data.exchange_rate}
                                    onChange={(e) =>
                                        payForm.setData('exchange_rate', e.target.value)
                                    }
                                    required
                                />
                            </Field>
                            <p className="text-xs font-medium text-teal-800 dark:text-teal-300">
                                ≈{' '}
                                {Number.isFinite(settledPreview)
                                    ? settledPreview.toLocaleString('en-US', {
                                          maximumFractionDigits: invCur?.precision ?? 2,
                                      })
                                    : '0'}{' '}
                                {invoice.currency}
                            </p>
                        </div>
                    )}
                    <Field label={t('Date')} error={payForm.errors.date}>
                        <Input
                            type="date"
                            value={payForm.data.date}
                            onChange={(e) => payForm.setData('date', e.target.value)}
                            required
                        />
                    </Field>
                    <Field label={t('Method')} error={payForm.errors.method}>
                        <Select
                            value={payForm.data.method}
                            onChange={(e) => payForm.setData('method', e.target.value)}
                        >
                            <option value="cash">{t('Cash')}</option>
                            <option value="card">{t('Card')}</option>
                            <option value="bank">{t('Bank transfer')}</option>
                            <option value="other">{t('Other')}</option>
                        </Select>
                    </Field>
                    <Field label={t('Reference')} error={payForm.errors.reference}>
                        <Input
                            value={payForm.data.reference}
                            onChange={(e) => payForm.setData('reference', e.target.value)}
                        />
                    </Field>
                    <div className="flex justify-end gap-2">
                        <Button type="button" variant="secondary" onClick={() => setPayOpen(false)}>
                            {t('Cancel')}
                        </Button>
                        <Button type="submit" disabled={payForm.processing}>
                            {t('Save')}
                        </Button>
                    </div>
                </form>
            </Modal>

            <Modal
                open={cancelOpen}
                title={t('Cancel invoice')}
                onClose={() => setCancelOpen(false)}
            >
                <form onSubmit={submitCancel} className="space-y-4">
                    <Field label={t('Cancellation reason')} error={cancelForm.errors.reason}>
                        <Textarea
                            value={cancelForm.data.reason}
                            onChange={(e) => cancelForm.setData('reason', e.target.value)}
                            required
                        />
                    </Field>
                    <div className="flex justify-end gap-2">
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={() => setCancelOpen(false)}
                        >
                            {t('Cancel')}
                        </Button>
                        <Button type="submit" variant="danger" disabled={cancelForm.processing}>
                            {t('Confirm')}
                        </Button>
                    </div>
                </form>
            </Modal>

            <Modal
                open={reversePaymentId !== null}
                title={t('Reverse payment')}
                onClose={() => setReversePaymentId(null)}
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
                            onClick={() => setReversePaymentId(null)}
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

function methodLabel(method: string): string {
    switch (method) {
        case 'cash':
            return 'Cash';
        case 'card':
            return 'Card';
        case 'bank':
            return 'Bank transfer';
        default:
            return 'Other';
    }
}
