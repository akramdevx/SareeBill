import { Head, Link, router, useForm } from '@inertiajs/react';
import { useMemo, useState } from 'react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Field,
    Input,
    PageHeader,
    Select,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption } from '@/lib/types';

interface RateHistoryRow {
    id: number;
    from_currency: string;
    to_currency: string;
    rate: number;
    effective_date: string;
    notes: string | null;
}

export default function ExchangeRatesIndex({
    default_currency,
    today,
    currencies,
    history,
}: {
    default_currency: string;
    today: string;
    currencies: Required<
        Pick<CurrencyOption, 'id' | 'code' | 'name' | 'symbol' | 'precision' | 'is_default'>
    > & { exchange_rate: number; active: boolean } extends infer T
        ? T[]
        : never;
    history: RateHistoryRow[];
}) {
    const { t } = useT();

    // Live Currency Converter (حاسبة المصارفة)
    const nonDefault =
        currencies.find((c) => !c.is_default)?.code ?? default_currency;
    const [calcAmount, setCalcAmount] = useState('100');
    const [calcFrom, setCalcFrom] = useState(nonDefault);
    const [calcTo, setCalcTo] = useState(default_currency);

    const converterResult = useMemo(() => {
        const amount = Number.parseFloat(calcAmount);
        const fromCur = currencies.find((c) => c.code === calcFrom);
        const toCur = currencies.find((c) => c.code === calcTo);
        if (!Number.isFinite(amount) || !fromCur || !toCur || toCur.exchange_rate <= 0) {
            return null;
        }
        const rate = fromCur.exchange_rate / toCur.exchange_rate;
        const converted = amount * rate;
        return {
            rate,
            converted,
            text: converted.toLocaleString('en-US', {
                minimumFractionDigits: toCur.precision,
                maximumFractionDigits: toCur.precision,
            }),
            symbol: toCur.symbol,
        };
    }, [calcAmount, calcFrom, calcTo, currencies]);

    const swapConverter = () => {
        setCalcFrom(calcTo);
        setCalcTo(calcFrom);
    };

    // Update / record rate form
    const form = useForm({
        from_currency: nonDefault,
        to_currency: default_currency,
        rate:
            String(
                currencies.find((c) => c.code === nonDefault)?.exchange_rate ?? 1,
            ),
        effective_date: today,
        notes: '',
    });

    const submitRate = (e: React.FormEvent) => {
        e.preventDefault();
        form.transform((data) => ({
            ...data,
            rate: Number.parseFloat(data.rate),
        }));
        form.post('/exchange-rates', {
            preserveScroll: true,
            onSuccess: () => form.setData('notes', ''),
        });
    };

    const removeHistory = (id: number) => {
        if (!confirm(t('Delete this exchange rate entry?'))) return;
        router.delete(`/exchange-rates/${id}`, { preserveScroll: true });
    };

    return (
        <AppShell>
            <Head title={t('Exchange rates')} />
            <PageHeader
                title={t('Exchange rates')}
                subtitle={`${t('Default currency')}: ${default_currency}`}
                actions={
                    <Link
                        href="/currencies"
                        className="inline-flex items-center rounded-xl border border-slate-200 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800"
                    >
                        {t('Manage currencies')}
                    </Link>
                }
            />

            {/* Current Exchange Rate Cards */}
            <div className="mb-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {currencies.map((cur) => (
                    <Card key={cur.code} className="p-5">
                        <div className="flex items-start justify-between">
                            <div>
                                <div className="flex items-center gap-2">
                                    <span className="font-mono text-lg font-bold text-slate-900 dark:text-white">
                                        {cur.code}
                                    </span>
                                    <span className="text-sm text-slate-500 dark:text-slate-400">
                                        ({cur.symbol})
                                    </span>
                                </div>
                                <p className="text-xs text-slate-500 dark:text-slate-400">
                                    {cur.name}
                                </p>
                            </div>
                            {cur.is_default ? (
                                <span className="rounded-full bg-teal-100 px-2.5 py-0.5 text-[11px] font-semibold text-teal-800 dark:bg-teal-900/50 dark:text-teal-300">
                                    {t('Default')}
                                </span>
                            ) : (
                                <button
                                    type="button"
                                    onClick={() => {
                                        form.setData((prev) => ({
                                            ...prev,
                                            from_currency: cur.code,
                                            to_currency: default_currency,
                                            rate: String(cur.exchange_rate),
                                        }));
                                    }}
                                    className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                >
                                    {t('Edit rate')}
                                </button>
                            )}
                        </div>
                        <div className="mt-4 border-t border-slate-100 pt-3 dark:border-slate-800">
                            {cur.is_default ? (
                                <p className="text-sm font-medium text-slate-600 dark:text-slate-300">
                                    {t('Base currency')} (1 = 1)
                                </p>
                            ) : (
                                <p className="font-mono text-xl font-bold text-slate-900 tabular-nums dark:text-white">
                                    1 {cur.code} ={' '}
                                    {cur.exchange_rate.toLocaleString('en-US', {
                                        maximumFractionDigits: 6,
                                    })}{' '}
                                    {default_currency}
                                </p>
                            )}
                        </div>
                    </Card>
                ))}
            </div>

            <div className="mb-6 grid gap-6 lg:grid-cols-2">
                {/* Interactive Currency Converter */}
                <Card className="p-6">
                    <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                        {t('Currency converter')}
                    </h2>
                    <div className="space-y-4">
                        <Field label={t('Amount')}>
                            <Input
                                type="number"
                                step="any"
                                min="0"
                                inputMode="decimal"
                                value={calcAmount}
                                onChange={(e) => setCalcAmount(e.target.value)}
                            />
                        </Field>
                        <div className="grid items-end gap-3 sm:grid-cols-[1fr_auto_1fr]">
                            <Field label={t('From currency')}>
                                <Select
                                    value={calcFrom}
                                    onChange={(e) => setCalcFrom(e.target.value)}
                                >
                                    {currencies.map((c) => (
                                        <option key={c.code} value={c.code}>
                                            {c.code} — {c.symbol}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Button
                                type="button"
                                variant="secondary"
                                onClick={swapConverter}
                                className="mb-0.5 px-3"
                                title={t('Swap')}
                            >
                                ⇄
                            </Button>
                            <Field label={t('To currency')}>
                                <Select
                                    value={calcTo}
                                    onChange={(e) => setCalcTo(e.target.value)}
                                >
                                    {currencies.map((c) => (
                                        <option key={c.code} value={c.code}>
                                            {c.code} — {c.symbol}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                        </div>

                        <div className="rounded-xl border border-teal-200/80 bg-teal-50/70 p-4 dark:border-teal-900/60 dark:bg-teal-950/40">
                            {converterResult ? (
                                <>
                                    <p className="text-xs font-medium text-teal-700 dark:text-teal-300">
                                        {t('Converted amount')}
                                    </p>
                                    <p className="mt-1 font-mono text-2xl font-bold text-teal-900 tabular-nums dark:text-teal-100">
                                        {converterResult.text} {calcTo}
                                    </p>
                                    <p className="mt-1 text-xs text-teal-700/80 dark:text-teal-300/80">
                                        1 {calcFrom} ={' '}
                                        {converterResult.rate.toLocaleString('en-US', {
                                            maximumFractionDigits: 6,
                                        })}{' '}
                                        {calcTo}
                                    </p>
                                </>
                            ) : (
                                <p className="text-sm text-slate-500">
                                    {t('Enter a valid amount to convert.')}
                                </p>
                            )}
                        </div>
                    </div>
                </Card>

                {/* Record / Update Exchange Rate Form */}
                <Card className="p-6">
                    <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                        {t('Update exchange rate')}
                    </h2>
                    <form onSubmit={submitRate} className="space-y-4">
                        <div className="grid gap-3 sm:grid-cols-2">
                            <Field
                                label={t('From currency')}
                                error={form.errors.from_currency}
                            >
                                <Select
                                    value={form.data.from_currency}
                                    onChange={(e) =>
                                        form.setData('from_currency', e.target.value)
                                    }
                                >
                                    {currencies.map((c) => (
                                        <option key={c.code} value={c.code}>
                                            {c.code} — {c.symbol}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                            <Field
                                label={t('To currency')}
                                error={form.errors.to_currency}
                            >
                                <Select
                                    value={form.data.to_currency}
                                    onChange={(e) =>
                                        form.setData('to_currency', e.target.value)
                                    }
                                >
                                    {currencies.map((c) => (
                                        <option key={c.code} value={c.code}>
                                            {c.code} — {c.symbol}
                                        </option>
                                    ))}
                                </Select>
                            </Field>
                        </div>
                        <div className="grid gap-3 sm:grid-cols-2">
                            <Field
                                label={`${t('Exchange rate')} (1 ${form.data.from_currency} = ? ${form.data.to_currency})`}
                                error={form.errors.rate}
                            >
                                <Input
                                    type="number"
                                    step="any"
                                    min="0.000001"
                                    inputMode="decimal"
                                    value={form.data.rate}
                                    onChange={(e) => form.setData('rate', e.target.value)}
                                    required
                                />
                            </Field>
                            <Field
                                label={t('Effective date')}
                                error={form.errors.effective_date}
                            >
                                <Input
                                    type="date"
                                    value={form.data.effective_date}
                                    onChange={(e) =>
                                        form.setData('effective_date', e.target.value)
                                    }
                                    required
                                />
                            </Field>
                        </div>
                        <Field label={t('Notes')} error={form.errors.notes}>
                            <Input
                                value={form.data.notes}
                                onChange={(e) => form.setData('notes', e.target.value)}
                                placeholder={t('Optional note...')}
                            />
                        </Field>
                        <div className="flex justify-end">
                            <Button type="submit" disabled={form.processing}>
                                {form.processing ? t('Saving...') : t('Save rate')}
                            </Button>
                        </div>
                    </form>
                </Card>
            </div>

            {/* Exchange Rate History */}
            <Card>
                <div className="border-b border-slate-100 px-5 py-4 dark:border-slate-800">
                    <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                        {t('Exchange rate history')}
                    </h2>
                </div>
                {history.length === 0 ? (
                    <EmptyState message={t('No exchange rate history yet.')} />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-100 bg-slate-50/70 text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:border-slate-800 dark:bg-slate-800/30 dark:text-slate-400">
                                <tr>
                                    <th className="px-5 py-3 text-start">{t('Date')}</th>
                                    <th className="px-5 py-3 text-start">{t('Pair')}</th>
                                    <th className="px-5 py-3 text-end">{t('Exchange rate')}</th>
                                    <th className="px-5 py-3 text-start">{t('Notes')}</th>
                                    <th className="px-5 py-3 text-end" />
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {history.map((row) => (
                                    <tr key={row.id} className="hover:bg-slate-50/70 dark:hover:bg-slate-800/40">
                                        <td className="px-5 py-3 tabular-nums text-slate-600 dark:text-slate-300">
                                            {row.effective_date}
                                        </td>
                                        <td className="px-5 py-3 font-mono font-semibold text-slate-900 dark:text-white">
                                            {row.from_currency} → {row.to_currency}
                                        </td>
                                        <td className="px-5 py-3 text-end font-mono tabular-nums text-slate-900 dark:text-white">
                                            1 {row.from_currency} ={' '}
                                            {row.rate.toLocaleString('en-US', {
                                                maximumFractionDigits: 6,
                                            })}{' '}
                                            {row.to_currency}
                                        </td>
                                        <td className="px-5 py-3 text-slate-500 dark:text-slate-400">
                                            {row.notes ?? '—'}
                                        </td>
                                        <td className="px-5 py-3 text-end">
                                            <button
                                                type="button"
                                                onClick={() => removeHistory(row.id)}
                                                className="text-xs font-medium text-rose-600 hover:underline dark:text-rose-400"
                                            >
                                                {t('Delete')}
                                            </button>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </Card>
        </AppShell>
    );
}
