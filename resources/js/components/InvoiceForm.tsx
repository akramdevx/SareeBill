import { useForm } from '@inertiajs/react';

import { Button, Card, Field, Input, LinkButton, Select, Textarea } from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption, CustomerOption, ProductOption } from '@/lib/types';

export interface InvoiceLineForm {
    product_id: number | null;
    description: string;
    unit: string;
    quantity: string;
    price: string;
}

export interface InvoiceFormValues {
    token: string;
    currency: string;
    customer_id: string;
    issue_date: string;
    due_date: string;
    discount_type: 'fixed' | 'percent';
    discount_value: string;
    tax_rate: string;
    notes: string;
    terms: string;
    revision: number | null;
    items: InvoiceLineForm[];
    issue: boolean;
}

function toNumber(value: string): number {
    const parsed = Number.parseFloat(value);
    return Number.isFinite(parsed) && parsed >= 0 ? parsed : 0;
}

function formatMoney(value: number, currency: string, format: string, precision: number): string {
    const num = value.toFixed(precision);
    return format === 'before' ? `${currency} ${num}` : `${num} ${currency}`;
}

export function InvoiceForm({
    initial,
    submitUrl,
    method,
    currency: initialCurrency,
    format,
    precision: initialPrecision,
    currencies,
    customers,
    products,
}: {
    initial: InvoiceFormValues;
    submitUrl: string;
    method: 'post' | 'put';
    currency: string;
    format: string;
    precision: number;
    currencies?: CurrencyOption[];
    customers: CustomerOption[];
    products: ProductOption[];
}) {
    const { t } = useT();
    const form = useForm<InvoiceFormValues>(initial);
    const activeCurrency = form.data.currency || initialCurrency;
    const selectedCurrencyOpt = currencies?.find((c) => c.code === activeCurrency);
    const currency = activeCurrency;
    const precision = selectedCurrencyOpt?.precision ?? initialPrecision;

    const subtotal = form.data.items.reduce(
        (sum, item) => sum + toNumber(item.quantity) * toNumber(item.price),
        0,
    );
    const discountRaw = toNumber(form.data.discount_value);
    const discount =
        form.data.discount_type === 'percent'
            ? (subtotal * Math.min(discountRaw, 100)) / 100
            : Math.min(discountRaw, subtotal);
    const taxable = Math.max(0, subtotal - discount);
    const taxRate = toNumber(form.data.tax_rate);
    const tax = (taxable * taxRate) / 100;
    const total = taxable + tax;

    const updateLine = (index: number, patch: Partial<InvoiceLineForm>) => {
        const next = form.data.items.map((line, i) => (i === index ? { ...line, ...patch } : line));
        form.setData('items', next);
    };

    const selectProduct = (index: number, productId: string) => {
        const product = products.find((p) => String(p.id) === productId);
        if (!product) {
            updateLine(index, { product_id: null });
            return;
        }
        updateLine(index, {
            product_id: product.id,
            description: product.name,
            unit: product.unit,
            price: product.price_decimal,
        });
    };

    const addLine = () => {
        form.setData('items', [
            ...form.data.items,
            { product_id: null, description: '', unit: 'pc', quantity: '1', price: '0' },
        ]);
    };

    const removeLine = (index: number) => {
        if (form.data.items.length <= 1) return;
        form.setData(
            'items',
            form.data.items.filter((_, i) => i !== index),
        );
    };

    const submit = (issue: boolean) => {
        form.transform((data) => ({
            ...data,
            customer_id: data.customer_id ? Number(data.customer_id) : null,
            issue,
        }));
        if (method === 'post') {
            form.post(submitUrl);
        } else {
            form.put(submitUrl);
        }
    };

    const errors = form.errors as Record<string, string | undefined>;

    return (
        <form
            onSubmit={(e) => {
                e.preventDefault();
                submit(false);
            }}
            className="space-y-6"
        >
            {errors.invoice && (
                <div className="rounded-lg border border-rose-200 bg-rose-50 px-4 py-3 text-sm text-rose-700 dark:border-rose-800 dark:bg-rose-950/60 dark:text-rose-200">
                    {errors.invoice}
                </div>
            )}

            <Card className="p-6">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={t('Customer')} error={errors.customer_id}>
                        <Select
                            value={form.data.customer_id}
                            onChange={(e) => form.setData('customer_id', e.target.value)}
                        >
                            <option value="">{t('Walk-in customer')}</option>
                            {customers.map((customer) => (
                                <option key={customer.id} value={customer.id}>
                                    {customer.name}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field label={t('Currency')} error={errors.currency}>
                        <Select
                            value={form.data.currency}
                            onChange={(e) => form.setData('currency', e.target.value)}
                        >
                            {currencies && currencies.length > 0 ? (
                                currencies.map((c) => (
                                    <option key={c.code} value={c.code}>
                                        {c.code} — {c.symbol}
                                    </option>
                                ))
                            ) : (
                                <option value={initialCurrency}>{initialCurrency}</option>
                            )}
                        </Select>
                    </Field>
                    <Field label={t('Issue date')} error={errors.issue_date}>
                        <Input
                            type="date"
                            value={form.data.issue_date}
                            onChange={(e) => form.setData('issue_date', e.target.value)}
                        />
                    </Field>
                    <Field label={t('Due date')} error={errors.due_date}>
                        <Input
                            type="date"
                            value={form.data.due_date}
                            onChange={(e) => form.setData('due_date', e.target.value)}
                        />
                    </Field>
                </div>
            </Card>

            <Card className="p-6">
                <div className="mb-4 flex items-center justify-between">
                    <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                        {t('Line items')}
                    </h2>
                    <Button type="button" variant="secondary" onClick={addLine}>
                        + {t('Add item')}
                    </Button>
                </div>

                {errors.items && (
                    <p className="mb-3 text-xs text-rose-600 dark:text-rose-400">{errors.items}</p>
                )}

                <div className="space-y-4">
                    {form.data.items.map((line, index) => {
                        const lineAmount = toNumber(line.quantity) * toNumber(line.price);
                        return (
                            <div
                                key={index}
                                className="rounded-lg border border-slate-200 p-4 dark:border-slate-800"
                            >
                                <div className="grid gap-3 md:grid-cols-12">
                                    <Field
                                        label={t('Select product')}
                                        className="md:col-span-3"
                                    >
                                        <Select
                                            value={line.product_id ? String(line.product_id) : ''}
                                            onChange={(e) => selectProduct(index, e.target.value)}
                                        >
                                            <option value="">{t('None')}</option>
                                            {products.map((product) => (
                                                <option key={product.id} value={product.id}>
                                                    {product.name} ({product.price_formatted})
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                    <Field
                                        label={t('Description')}
                                        error={errors[`items.${index}.description`]}
                                        className="md:col-span-4"
                                    >
                                        <Input
                                            value={line.description}
                                            onChange={(e) =>
                                                updateLine(index, { description: e.target.value })
                                            }
                                            required
                                        />
                                    </Field>
                                    <Field label={t('Unit')} className="md:col-span-1">
                                        <Input
                                            value={line.unit}
                                            onChange={(e) =>
                                                updateLine(index, { unit: e.target.value })
                                            }
                                        />
                                    </Field>
                                    <Field
                                        label={t('Quantity')}
                                        error={errors[`items.${index}.quantity`]}
                                        className="md:col-span-2"
                                    >
                                        <Input
                                            inputMode="decimal"
                                            value={line.quantity}
                                            onChange={(e) =>
                                                updateLine(index, { quantity: e.target.value })
                                            }
                                            required
                                        />
                                    </Field>
                                    <Field
                                        label={t('Price')}
                                        error={errors[`items.${index}.price`]}
                                        className="md:col-span-2"
                                    >
                                        <Input
                                            inputMode="decimal"
                                            value={line.price}
                                            onChange={(e) =>
                                                updateLine(index, { price: e.target.value })
                                            }
                                            required
                                        />
                                    </Field>
                                </div>
                                <div className="mt-3 flex items-center justify-between text-sm">
                                    <button
                                        type="button"
                                        onClick={() => removeLine(index)}
                                        disabled={form.data.items.length <= 1}
                                        className="text-xs font-medium text-rose-600 hover:underline disabled:opacity-40 dark:text-rose-400"
                                    >
                                        {t('Remove')}
                                    </button>
                                    <span className="font-medium text-slate-900 tabular-nums dark:text-white">
                                        {formatMoney(lineAmount, currency, format, precision)}
                                    </span>
                                </div>
                            </div>
                        );
                    })}
                </div>
            </Card>

            <div className="grid gap-6 lg:grid-cols-12">
                <Card className="space-y-4 p-6 lg:col-span-7">
                    <Field label={t('Terms')} error={errors.terms}>
                        <Textarea
                            value={form.data.terms}
                            onChange={(e) => form.setData('terms', e.target.value)}
                        />
                    </Field>
                    <Field label={t('Notes')} error={errors.notes}>
                        <Textarea
                            value={form.data.notes}
                            onChange={(e) => form.setData('notes', e.target.value)}
                        />
                    </Field>
                </Card>

                <Card className="space-y-4 p-6 lg:col-span-5">
                    <div className="grid grid-cols-2 gap-3">
                        <Field label={t('Discount type')} error={errors.discount_type}>
                            <Select
                                value={form.data.discount_type}
                                onChange={(e) =>
                                    form.setData(
                                        'discount_type',
                                        e.target.value as 'fixed' | 'percent',
                                    )
                                }
                            >
                                <option value="fixed">{t('Fixed')}</option>
                                <option value="percent">{t('Percent')} (%)</option>
                            </Select>
                        </Field>
                        <Field label={t('Discount')} error={errors.discount_value}>
                            <Input
                                inputMode="decimal"
                                value={form.data.discount_value}
                                onChange={(e) => form.setData('discount_value', e.target.value)}
                            />
                        </Field>
                    </div>
                    <Field label={`${t('Tax rate')} (%)`} error={errors.tax_rate}>
                        <Input
                            inputMode="decimal"
                            value={form.data.tax_rate}
                            onChange={(e) => form.setData('tax_rate', e.target.value)}
                        />
                    </Field>

                    <dl className="space-y-2 border-t border-slate-200 pt-4 text-sm dark:border-slate-800">
                        <div className="flex justify-between">
                            <dt className="text-slate-500 dark:text-slate-400">{t('Subtotal')}</dt>
                            <dd className="tabular-nums">
                                {formatMoney(subtotal, currency, format, precision)}
                            </dd>
                        </div>
                        {discount > 0 && (
                            <div className="flex justify-between">
                                <dt className="text-slate-500 dark:text-slate-400">
                                    {t('Discount')}
                                </dt>
                                <dd className="text-rose-600 tabular-nums dark:text-rose-400">
                                    -{formatMoney(discount, currency, format, precision)}
                                </dd>
                            </div>
                        )}
                        {taxRate > 0 && (
                            <div className="flex justify-between">
                                <dt className="text-slate-500 dark:text-slate-400">
                                    {t('Tax')} ({taxRate}%)
                                </dt>
                                <dd className="tabular-nums">
                                    {formatMoney(tax, currency, format, precision)}
                                </dd>
                            </div>
                        )}
                        <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-semibold dark:border-slate-800">
                            <dt>{t('Total')}</dt>
                            <dd className="tabular-nums">
                                {formatMoney(total, currency, format, precision)}
                            </dd>
                        </div>
                    </dl>

                    <div className="flex flex-wrap items-center justify-end gap-2 pt-2">
                        <LinkButton href="/invoices" variant="secondary">
                            {t('Cancel')}
                        </LinkButton>
                        <Button type="submit" variant="secondary" disabled={form.processing}>
                            {form.processing ? t('Saving...') : t('Save draft')}
                        </Button>
                        <Button
                            type="button"
                            disabled={form.processing}
                            onClick={() => submit(true)}
                        >
                            {t('Save & issue')}
                        </Button>
                    </div>
                </Card>
            </div>
        </form>
    );
}
