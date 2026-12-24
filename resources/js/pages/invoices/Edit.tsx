import { Head } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { InvoiceForm } from '@/components/InvoiceForm';
import { LinkButton, PageHeader } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption, CustomerOption, ProductOption } from '@/lib/types';

interface DraftInvoice {
    id: number;
    token: string;
    currency: string;
    format: string;
    precision: number;
    customer_id: number | null;
    issue_date: string;
    due_date: string | null;
    discount_type: 'fixed' | 'percent';
    discount_value: string;
    tax_rate: string;
    notes: string | null;
    terms: string | null;
    revision: number;
    items: Array<{
        product_id: number | null;
        description: string;
        unit: string | null;
        quantity: string;
        price: string;
    }>;
}

export default function InvoicesEdit({
    invoice,
    currencies,
    customers,
    products,
}: {
    invoice: DraftInvoice;
    currencies: CurrencyOption[];
    customers: CustomerOption[];
    products: ProductOption[];
}) {
    const { t } = useT();

    return (
        <AppShell>
            <Head title={`${t('Edit invoice')} #${invoice.id}`} />
            <PageHeader
                title={`${t('Edit invoice')} #${invoice.id}`}
                actions={
                    <div className="flex gap-2">
                        <a
                            href={`/invoices/${invoice.id}/preview`}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                        >
                            {t('Preview')}
                        </a>
                        <LinkButton href="/invoices" variant="secondary">
                            {t('Back')}
                        </LinkButton>
                    </div>
                }
            />
            <InvoiceForm
                submitUrl={`/invoices/${invoice.id}`}
                method="put"
                currency={invoice.currency}
                format={invoice.format}
                precision={invoice.precision}
                currencies={currencies}
                customers={customers}
                products={products}
                initial={{
                    token: invoice.token,
                    currency: invoice.currency,
                    customer_id: invoice.customer_id ? String(invoice.customer_id) : '',
                    issue_date: invoice.issue_date,
                    due_date: invoice.due_date ?? '',
                    discount_type: invoice.discount_type,
                    discount_value: invoice.discount_value,
                    tax_rate: invoice.tax_rate,
                    notes: invoice.notes ?? '',
                    terms: invoice.terms ?? '',
                    revision: invoice.revision,
                    issue: false,
                    items: invoice.items.map((item) => ({
                        product_id: item.product_id,
                        description: item.description,
                        unit: item.unit ?? 'pc',
                        quantity: item.quantity,
                        price: item.price,
                    })),
                }}
            />
        </AppShell>
    );
}
