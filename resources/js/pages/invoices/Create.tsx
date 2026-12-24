import { Head } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { InvoiceForm } from '@/components/InvoiceForm';
import { LinkButton, PageHeader } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption, CustomerOption, ProductOption } from '@/lib/types';

export default function InvoicesCreate({
    token,
    currency,
    format,
    precision,
    currencies,
    default_tax_rate,
    default_terms,
    default_customer_id,
    issue_date,
    customers,
    products,
}: {
    token: string;
    currency: string;
    format: string;
    precision: number;
    currencies: CurrencyOption[];
    default_tax_rate: string;
    default_terms: string | null;
    default_customer_id?: number | null;
    issue_date: string;
    customers: CustomerOption[];
    products: ProductOption[];
}) {
    const { t } = useT();

    return (
        <AppShell>
            <Head title={t('Create invoice')} />
            <PageHeader
                title={t('Create invoice')}
                actions={
                    <LinkButton href="/invoices" variant="secondary">
                        {t('Back')}
                    </LinkButton>
                }
            />
            <InvoiceForm
                submitUrl="/invoices"
                method="post"
                currency={currency}
                format={format}
                precision={precision}
                currencies={currencies}
                customers={customers}
                products={products}
                initial={{
                    token,
                    currency,
                    customer_id: default_customer_id ? String(default_customer_id) : '',
                    issue_date,
                    due_date: '',
                    discount_type: 'fixed',
                    discount_value: '0',
                    tax_rate: default_tax_rate || '0',
                    notes: '',
                    terms: default_terms ?? '',
                    revision: null,
                    issue: false,
                    items: [
                        { product_id: null, description: '', unit: 'pc', quantity: '1', price: '0' },
                    ],
                }}
            />
        </AppShell>
    );
}
