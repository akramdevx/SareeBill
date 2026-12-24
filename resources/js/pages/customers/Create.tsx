import { Head, useForm } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { Button, Card, Field, Input, LinkButton, PageHeader, Textarea } from '@/components/ui';
import { useT } from '@/lib/i18n';

export default function CustomersCreate() {
    const { t } = useT();
    const form = useForm({
        name: '',
        phone: '',
        email: '',
        tax_id: '',
        address: '',
        notes: '',
    });

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post('/customers');
    };

    return (
        <AppShell>
            <Head title={t('Create customer')} />
            <PageHeader
                title={t('Create customer')}
                actions={
                    <LinkButton href="/customers" variant="secondary">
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
                    <div className="flex justify-end gap-2">
                        <LinkButton href="/customers" variant="secondary">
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
