import { Head, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    Field,
    Input,
    LinkButton,
    PageHeader,
    Select,
    Textarea,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption } from '@/lib/types';

interface ProductEditData {
    id: number;
    name: string;
    sku: string | null;
    type: 'product' | 'service';
    description: string | null;
    unit: string;
    currency: string;
    price: string;
    active: boolean;
}

export default function ProductsEdit({
    product,
    currency,
    currencies,
}: {
    product: ProductEditData;
    currency: string;
    currencies: CurrencyOption[];
}) {
    const { t } = useT();
    const form = useForm({
        name: product.name,
        sku: product.sku ?? '',
        type: product.type,
        description: product.description ?? '',
        unit: product.unit,
        currency: product.currency ?? '',
        price: product.price,
        active: product.active,
    });
    const effectiveCurrency = form.data.currency || currency;

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.put(`/products/${product.id}`);
    };

    return (
        <AppShell>
            <Head title={`${t('Edit product')} — ${product.name}`} />
            <PageHeader
                title={product.name}
                actions={
                    <LinkButton href="/products" variant="secondary">
                        {t('Back')}
                    </LinkButton>
                }
            />
            <Card className="max-w-3xl p-6">
                <form onSubmit={submit} className="space-y-4">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('Name')} error={form.errors.name}>
                            <Input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                required
                            />
                        </Field>
                        <Field label={t('SKU')} error={form.errors.sku}>
                            <Input
                                value={form.data.sku}
                                onChange={(e) => form.setData('sku', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Type')} error={form.errors.type}>
                            <Select
                                value={form.data.type}
                                onChange={(e) =>
                                    form.setData('type', e.target.value as 'product' | 'service')
                                }
                            >
                                <option value="product">{t('Product')}</option>
                                <option value="service">{t('Service')}</option>
                            </Select>
                        </Field>
                        <Field label={t('Unit')} error={form.errors.unit}>
                            <Input
                                value={form.data.unit}
                                onChange={(e) => form.setData('unit', e.target.value)}
                                required
                            />
                        </Field>
                        <Field label={t('Currency')} error={form.errors.currency}>
                            <Select
                                value={form.data.currency}
                                onChange={(e) => form.setData('currency', e.target.value)}
                            >
                                <option value="">
                                    {t('Default currency')} ({currency})
                                </option>
                                {currencies.map((c) => (
                                    <option key={c.code} value={c.code}>
                                        {c.code} — {c.name} ({c.symbol})
                                    </option>
                                ))}
                            </Select>
                        </Field>
                        <Field
                            label={`${t('Price')} (${effectiveCurrency})`}
                            error={form.errors.price}
                        >
                            <Input
                                inputMode="decimal"
                                value={form.data.price}
                                onChange={(e) => form.setData('price', e.target.value)}
                                required
                            />
                        </Field>
                    </div>
                    <Field label={t('Description')} error={form.errors.description}>
                        <Textarea
                            value={form.data.description}
                            onChange={(e) => form.setData('description', e.target.value)}
                        />
                    </Field>
                    <label className="flex items-center gap-2 text-sm text-slate-700 dark:text-slate-300">
                        <input
                            type="checkbox"
                            checked={form.data.active}
                            onChange={(e) => form.setData('active', e.target.checked)}
                            className="rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                        />
                        {t('Active')}
                    </label>
                    <div className="flex justify-end gap-2">
                        <LinkButton href="/products" variant="secondary">
                            {t('Cancel')}
                        </LinkButton>
                        <Button type="submit" disabled={form.processing}>
                            {t('Save')}
                        </Button>
                    </div>
                </form>
            </Card>
        </AppShell>
    );
}
