import { Head, Link } from '@inertiajs/react';

import { AppShell } from '@/components/AppShell';
import { Card, EmptyState, LinkButton, PageHeader, StatusBadge } from '@/components/ui';
import { useT } from '@/lib/i18n';

interface Kpis {
    today_sales_formatted: string;
    today_count: number;
    month_sales_formatted: string;
    month_count: number;
    collected_month_formatted: string;
    payment_count: number;
    outstanding_formatted: string;
    overdue_count: number;
}

interface TrendPoint {
    date: string;
    label: string;
    sales: number;
    collected: number;
}

interface InvoiceRow {
    id: number;
    number: string | null;
    customer_name: string;
    issue_date: string;
    due_date: string | null;
    status: string;
    formatted_total: string;
    formatted_balance: string;
}

function TrendChart({ data }: { data: TrendPoint[] }) {
    const { t } = useT();
    const width = 640;
    const height = 220;
    const padX = 36;
    const padY = 20;
    const innerW = width - padX * 2;
    const innerH = height - padY * 2;

    const maxVal = Math.max(
        1,
        ...data.map((point) => Math.max(point.sales, point.collected)),
    );
    const stepX = data.length > 1 ? innerW / (data.length - 1) : innerW;

    const toPoints = (getter: (point: TrendPoint) => number) =>
        data
            .map((point, index) => {
                const x = padX + index * stepX;
                const y = padY + innerH - (getter(point) / maxVal) * innerH;
                return `${x.toFixed(1)},${y.toFixed(1)}`;
            })
            .join(' ');

    return (
        <div>
            <div className="mb-3 flex flex-wrap items-center gap-4 text-xs">
                <span className="inline-flex items-center gap-1.5 text-slate-600 dark:text-slate-300">
                    <span className="h-2.5 w-2.5 rounded-full bg-teal-600" />
                    {t('Sales')}
                </span>
                <span className="inline-flex items-center gap-1.5 text-slate-600 dark:text-slate-300">
                    <span className="h-2.5 w-2.5 rounded-full bg-slate-500" />
                    {t('Collected')}
                </span>
            </div>
            <div className="overflow-x-auto">
                <svg
                    viewBox={`0 0 ${width} ${height}`}
                    className="h-56 w-full min-w-[480px]"
                    role="img"
                    aria-label={t('14-day sales & collections')}
                >
                    {[0, 0.25, 0.5, 0.75, 1].map((ratio) => {
                        const y = padY + innerH * (1 - ratio);
                        return (
                            <line
                                key={ratio}
                                x1={padX}
                                y1={y}
                                x2={width - padX}
                                y2={y}
                                className="stroke-slate-200 dark:stroke-slate-800"
                                strokeWidth={1}
                            />
                        );
                    })}
                    <polyline
                        fill="none"
                        stroke="#0d9488"
                        strokeWidth={2.5}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        points={toPoints((point) => point.sales)}
                    />
                    <polyline
                        fill="none"
                        stroke="#64748b"
                        strokeWidth={2}
                        strokeDasharray="4 4"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                        points={toPoints((point) => point.collected)}
                    />
                    {data.map((point, index) => {
                        const x = padX + index * stepX;
                        return index % 2 === 0 || index === data.length - 1 ? (
                            <text
                                key={point.date}
                                x={x}
                                y={height - 4}
                                textAnchor="middle"
                                className="fill-slate-400 text-[10px]"
                            >
                                {point.label}
                            </text>
                        ) : null;
                    })}
                </svg>
            </div>
        </div>
    );
}

function InvoiceTable({ rows }: { rows: InvoiceRow[] }) {
    const { t } = useT();
    if (rows.length === 0) return <EmptyState />;

    return (
        <div className="overflow-x-auto">
            <table className="w-full text-start text-sm">
                <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800 dark:text-slate-400">
                    <tr>
                        <th className="px-4 py-3 text-start font-medium">{t('Number')}</th>
                        <th className="px-4 py-3 text-start font-medium">{t('Customer')}</th>
                        <th className="px-4 py-3 text-start font-medium">{t('Status')}</th>
                        <th className="px-4 py-3 text-end font-medium">{t('Total')}</th>
                        <th className="px-4 py-3 text-end font-medium">{t('Balance')}</th>
                    </tr>
                </thead>
                <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                    {rows.map((row) => (
                        <tr
                            key={row.id}
                            className="hover:bg-slate-50 dark:hover:bg-slate-800/50"
                        >
                            <td className="px-4 py-3 font-medium">
                                <Link
                                    href={
                                        row.status === 'draft'
                                            ? `/invoices/${row.id}/edit`
                                            : `/invoices/${row.id}`
                                    }
                                    className="text-teal-700 hover:underline dark:text-teal-400"
                                >
                                    {row.number ?? `#${row.id}`}
                                </Link>
                            </td>
                            <td className="px-4 py-3 text-slate-700 dark:text-slate-300">
                                {row.customer_name}
                            </td>
                            <td className="px-4 py-3">
                                <StatusBadge status={row.status} />
                            </td>
                            <td className="px-4 py-3 text-end tabular-nums">
                                {row.formatted_total}
                            </td>
                            <td className="px-4 py-3 text-end font-medium tabular-nums">
                                {row.formatted_balance}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}

export default function Dashboard({
    kpis,
    trend,
    overdue,
    recent,
}: {
    kpis: Kpis;
    trend: TrendPoint[];
    overdue: InvoiceRow[];
    recent: InvoiceRow[];
}) {
    const { t } = useT();

    const cards = [
        {
            label: t('Today sales'),
            value: kpis.today_sales_formatted,
            hint: `${kpis.today_count} ${t('invoices')}`,
            href: '/invoices',
            danger: false,
        },
        {
            label: t('This month sales'),
            value: kpis.month_sales_formatted,
            hint: `${kpis.month_count} ${t('invoices')}`,
            href: '/reports?type=sales',
            danger: false,
        },
        {
            label: t('Collected this month'),
            value: kpis.collected_month_formatted,
            hint: `${kpis.payment_count} ${t('payments')}`,
            href: '/reports?type=payments',
            danger: false,
        },
        {
            label: t('Outstanding'),
            value: kpis.outstanding_formatted,
            hint: `${kpis.overdue_count} ${t('overdue')}`,
            href: '/reports?type=open',
            danger: kpis.overdue_count > 0,
        },
    ];

    return (
        <AppShell>
            <Head title={t('Dashboard')} />
            <PageHeader
                title={t('Dashboard')}
                actions={
                    <LinkButton href="/invoices/create">+ {t('New invoice')}</LinkButton>
                }
            />

            <div className="mb-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                {cards.map((card) => (
                    <Link key={card.label} href={card.href} className="block">
                        <Card className="p-5 transition-colors hover:border-teal-500/60">
                            <p className="text-xs font-medium text-slate-500 dark:text-slate-400">
                                {card.label}
                            </p>
                            <p className="mt-2 text-2xl font-semibold text-slate-900 tabular-nums dark:text-white">
                                {card.value}
                            </p>
                            <p
                                className={`mt-1 text-xs ${
                                    card.danger
                                        ? 'font-medium text-rose-600 dark:text-rose-400'
                                        : 'text-slate-500 dark:text-slate-400'
                                }`}
                            >
                                {card.hint}
                            </p>
                        </Card>
                    </Link>
                ))}
            </div>

            <Card className="mb-6 p-6">
                <h2 className="mb-4 text-base font-semibold text-slate-900 dark:text-white">
                    {t('14-day sales & collections')}
                </h2>
                <TrendChart data={trend} />
            </Card>

            <div className="grid gap-6 xl:grid-cols-2">
                <Card>
                    <div className="border-b border-slate-200 px-5 py-4 dark:border-slate-800">
                        <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                            {t('Overdue invoices')}
                        </h2>
                    </div>
                    <InvoiceTable rows={overdue} />
                </Card>

                <Card>
                    <div className="border-b border-slate-200 px-5 py-4 dark:border-slate-800">
                        <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                            {t('Recent invoices')}
                        </h2>
                    </div>
                    <InvoiceTable rows={recent} />
                </Card>
            </div>
        </AppShell>
    );
}
