import { Head, Link, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    Field,
    Input,
    PageHeader,
    Select,
    Textarea,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { CurrencyOption } from '@/lib/types';

interface SettingsData {
    name: string;
    logo: string | null;
    phone: string | null;
    email: string | null;
    tax_id: string | null;
    address: string | null;
    terms: string | null;
    footer: string | null;
    currency: string;
    format: string;
    locale: string;
    prefix: string;
    tax_rate: string;
}

export default function SettingsEdit({
    settings,
    currencies,
}: {
    settings: SettingsData;
    currencies: CurrencyOption[];
}) {
    const { t } = useT();
    const form = useForm({
        name: settings.name,
        tax_id: settings.tax_id ?? '',
        phone: settings.phone ?? '',
        email: settings.email ?? '',
        address: settings.address ?? '',
        logo: null as File | null,
        currency: settings.currency,
        format: settings.format,
        locale: settings.locale,
        prefix: settings.prefix,
        tax_rate: settings.tax_rate,
        terms: settings.terms ?? '',
        footer: settings.footer ?? '',
        _method: 'put',
    });

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post('/settings', { forceFormData: true });
    };

    return (
        <AppShell>
            <Head title={t('Settings')} />
            <PageHeader title={t('Settings')} />

            <form onSubmit={submit} className="max-w-4xl space-y-6">
                <Card className="p-6">
                    <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                        {t('Business details')}
                    </h2>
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
                        <Field
                            label={t('Address')}
                            error={form.errors.address}
                            className="sm:col-span-2"
                        >
                            <Textarea
                                value={form.data.address}
                                onChange={(e) => form.setData('address', e.target.value)}
                            />
                        </Field>
                        <Field label={t('Logo')} error={form.errors.logo} className="sm:col-span-2">
                            <Input
                                type="file"
                                accept="image/png,image/jpeg"
                                onChange={(e) =>
                                    form.setData('logo', e.target.files?.[0] ?? null)
                                }
                            />
                        </Field>
                    </div>
                </Card>

                <Card className="p-6">
                    <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                        {t('Defaults')}
                    </h2>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field label={t('Default currency')} error={form.errors.currency}>
                            <Select
                                value={form.data.currency}
                                onChange={(e) => form.setData('currency', e.target.value)}
                            >
                                {currencies.map((c) => (
                                    <option key={c.code} value={c.code}>
                                        {c.code} — {c.name} ({c.symbol})
                                    </option>
                                ))}
                            </Select>
                            <p className="mt-1 text-xs">
                                <Link
                                    href="/currencies"
                                    className="text-teal-700 hover:underline dark:text-teal-400"
                                >
                                    {t('Manage currencies')}
                                </Link>
                            </p>
                        </Field>
                        <Field label={t('Currency format')} error={form.errors.format}>
                            <Select
                                value={form.data.format}
                                onChange={(e) => form.setData('format', e.target.value)}
                            >
                                <option value="before">{form.data.currency} 12.34</option>
                                <option value="after">12.34 {form.data.currency}</option>
                            </Select>
                        </Field>
                        <Field label={t('Default language')} error={form.errors.locale}>
                            <Select
                                value={form.data.locale}
                                onChange={(e) => form.setData('locale', e.target.value)}
                            >
                                <option value="ar">العربية</option>
                                <option value="en">English</option>
                            </Select>
                        </Field>
                        <Field label={t('Invoice prefix')} error={form.errors.prefix}>
                            <Input
                                value={form.data.prefix}
                                onChange={(e) => form.setData('prefix', e.target.value)}
                                required
                            />
                        </Field>
                        <Field label={`${t('Tax rate')} (%)`} error={form.errors.tax_rate}>
                            <Input
                                inputMode="decimal"
                                value={form.data.tax_rate}
                                onChange={(e) => form.setData('tax_rate', e.target.value)}
                                required
                            />
                        </Field>
                        <Field
                            label={t('Terms')}
                            error={form.errors.terms}
                            className="sm:col-span-2"
                        >
                            <Textarea
                                value={form.data.terms}
                                onChange={(e) => form.setData('terms', e.target.value)}
                            />
                        </Field>
                        <Field
                            label={t('Footer')}
                            error={form.errors.footer}
                            className="sm:col-span-2"
                        >
                            <Textarea
                                value={form.data.footer}
                                onChange={(e) => form.setData('footer', e.target.value)}
                            />
                        </Field>
                    </div>
                </Card>

                <div className="flex justify-end">
                    <Button type="submit" disabled={form.processing}>
                        {form.processing ? t('Saving...') : t('Save')}
                    </Button>
                </div>
            </form>
        </AppShell>
    );
}
