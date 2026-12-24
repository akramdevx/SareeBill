import { Head, router, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    Field,
    Input,
    LinkButton,
    PageHeader,
    Select,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption } from '@/lib/types';

export default function CurrenciesEdit({
    currency,
}: {
    currency: Required<
        Pick<
            CurrencyOption,
            | 'id'
            | 'code'
            | 'name'
            | 'symbol'
            | 'precision'
            | 'exchange_rate'
            | 'active'
            | 'is_default'
            | 'invoice_count'
            | 'product_count'
        >
    >;
}) {
    const { t } = useT();
    const inUse = currency.invoice_count > 0 || currency.product_count > 0;
    const form = useForm({
        code: currency.code,
        name: currency.name,
        symbol: currency.symbol,
        precision: currency.precision,
        exchange_rate: String(currency.exchange_rate ?? 1),
        active: currency.active,
        is_default: currency.is_default,
    });

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            exchange_rate: Number.parseFloat(data.exchange_rate) || 1,
        }));
        form.put(`/currencies/${currency.id}`);
    };

    const remove = () => {
        if (!confirm(t('Delete this currency?'))) return;
        router.delete(`/currencies/${currency.id}`);
    };

    return (
        <AppShell>
            <Head title={`${t('Edit currency')} — ${currency.code}`} />
            <PageHeader
                title={`${currency.code} — ${currency.name}`}
                subtitle={currency.is_default ? t('Default currency') : undefined}
                actions={
                    <LinkButton href="/currencies" variant="secondary">
                        {t('Back')}
                    </LinkButton>
                }
            />
            <Card className="max-w-2xl p-6">
                <form onSubmit={submit} className="space-y-4">
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field
                            label={t('Code')}
                            error={form.errors.code}
                            hint={
                                inUse
                                    ? t('Code is locked because this currency is used.')
                                    : undefined
                            }
                        >
                            <Input
                                value={form.data.code}
                                disabled={inUse}
                                onChange={(e) =>
                                    form.setData('code', e.target.value.toUpperCase())
                                }
                                maxLength={10}
                                required
                            />
                        </Field>
                        <Field label={t('Symbol')} error={form.errors.symbol}>
                            <Input
                                value={form.data.symbol}
                                onChange={(e) => form.setData('symbol', e.target.value)}
                                maxLength={16}
                                required
                            />
                        </Field>
                        <Field label={t('Name')} error={form.errors.name}>
                            <Input
                                value={form.data.name}
                                onChange={(e) => form.setData('name', e.target.value)}
                                required
                            />
                        </Field>
                        <Field label={t('Decimals')} error={form.errors.precision}>
                            <Select
                                value={form.data.precision}
                                onChange={(e) =>
                                    form.setData('precision', Number(e.target.value))
                                }
                            >
                                <option value={0}>0 (e.g. 1,500)</option>
                                <option value={1}>1 (e.g. 1,500.0)</option>
                                <option value={2}>2 (e.g. 1,500.00)</option>
                                <option value={3}>3 (e.g. 1,500.000)</option>
                                <option value={4}>4 (e.g. 1,500.0000)</option>
                            </Select>
                        </Field>
                        <Field
                            label={t('Exchange rate')}
                            error={form.errors.exchange_rate}
                        >
                            <Input
                                type="number"
                                step="any"
                                min="0.000001"
                                inputMode="decimal"
                                disabled={form.data.is_default}
                                value={form.data.is_default ? '1' : form.data.exchange_rate}
                                onChange={(e) => form.setData('exchange_rate', e.target.value)}
                                required
                            />
                        </Field>
                    </div>
                    <div className="flex flex-wrap gap-6 pt-1">
                        <label className="flex items-center gap-2 text-sm text-slate-700 dark:text-slate-300">
                            <input
                                type="checkbox"
                                checked={form.data.active}
                                disabled={form.data.is_default}
                                onChange={(e) => form.setData('active', e.target.checked)}
                                className="rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                            />
                            {t('Active')}
                        </label>
                        <label className="flex items-center gap-2 text-sm text-slate-700 dark:text-slate-300">
                            <input
                                type="checkbox"
                                checked={form.data.is_default}
                                disabled={currency.is_default}
                                onChange={(e) => {
                                    const checked = e.target.checked;
                                    form.setData((prev) => ({
                                        ...prev,
                                        is_default: checked,
                                        active: checked ? true : prev.active,
                                    }));
                                }}
                                className="rounded border-slate-300 text-teal-700 focus:ring-teal-600"
                            />
                            {t('Default currency')}
                        </label>
                    </div>
                    <div className="flex items-center justify-between pt-2">
                        {!currency.is_default && !inUse ? (
                            <Button type="button" variant="danger" onClick={remove}>
                                {t('Delete')}
                            </Button>
                        ) : (
                            <span />
                        )}
                        <div className="flex gap-2">
                            <LinkButton href="/currencies" variant="secondary">
                                {t('Cancel')}
                            </LinkButton>
                            <Button type="submit" disabled={form.processing}>
                                {t('Save')}
                            </Button>
                        </div>
                    </div>
                </form>
            </Card>
        </AppShell>
    );
}
