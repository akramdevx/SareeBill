import { Head, Link, router } from '@inertiajs/react';

import {
    AlertIcon,
    PaymentsIcon,
    PlusIcon,
    TrendUpIcon,
    WalletIcon,
} from '@/components/Icons';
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
    const width = 680;
    const height = 240;
    const padX = 28;
    const padTop = 18;
    const padBottom = 28;
    const innerW = width - padX * 2;
    const innerH = height - padTop - padBottom;

    const maxVal = Math.max(
        1,
        ...data.map((point) => Math.max(point.sales, point.collected)),
    );
    const stepX = data.length > 1 ? innerW / (data.length - 1) : innerW;

    const coords = (getter: (point: TrendPoint) => number) =>
        data.map((point, index) => ({
            x: padX + index * stepX,
            y: padTop + innerH - (getter(point) / maxVal) * innerH,
            label: point.label,
            date: point.date,
        }));

    const salesCoords = coords((point) => point.sales);
    const collectedCoords = coords((point) => point.collected);

    const linePath = (pts: { x: number; y: number }[]) =>
        pts.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(' ');

    const areaPath =
        salesCoords.length > 0
            ? `${linePath(salesCoords)} L ${salesCoords[salesCoords.length - 1].x.toFixed(1)} ${(
                  padTop + innerH
              ).toFixed(1)} L ${salesCoords[0].x.toFixed(1)} ${(padTop + innerH).toFixed(1)} Z`
            : '';

    return (
        <div>
            <div className="mb-4 flex flex-wrap items-center gap-5 text-xs font-medium">
                <span className="inline-flex items-center gap-2 text-slate-600 dark:text-slate-300">
                    <span className="h-2.5 w-2.5 rounded-full bg-teal-600 ring-2 ring-teal-600/20" />
                    {t('Sales')}
                </span>
                <span className="inline-flex items-center gap-2 text-slate-600 dark:text-slate-300">
                    <span className="h-0.5 w-4 rounded-full border-t-2 border-dashed border-slate-500" />
                    {t('Collected')}
                </span>
            </div>
            <div className="overflow-x-auto">
                <svg
                    viewBox={`0 0 ${width} ${height}`}
                    className="h-60 w-full min-w-[480px]"
                    role="img"
                    aria-label={t('14-day sales & collections')}
                >
                    <defs>
                        <linearGradient id="salesAreaGrad" x1="0" y1="0" x2="0" y2="1">
                            <stop offset="0%" stopColor="#0d9488" stopOpacity="0.22" />
                            <stop offset="100%" stopColor="#0d9488" stopOpacity="0.0" />
                        </linearGradient>
                    </defs>

                    {[0, 0.25, 0.5, 0.75, 1].map((ratio) => {
                        const y = padTop + innerH * (1 - ratio);
                        return (
                            <line
                                key={ratio}
                                x1={padX}
                                y1={y}
                                x2={width - padX}
                                y2={y}
                                strokeDasharray={ratio === 0 ? undefined : '3 4'}
                                className="stroke-slate-200/80 dark:stroke-slate-800"
                                strokeWidth={1}
                            />
                        );
                    })}

                    {areaPath && <path d={areaPath} fill="url(#salesAreaGrad)" />}

                    <path
                        d={linePath(collectedCoords)}
                        fill="none"
                        stroke="#64748b"
                        strokeWidth={2}
                        strokeDasharray="5 5"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    />
                    <path
                        d={linePath(salesCoords)}
                        fill="none"
                        stroke="#0d9488"
                        strokeWidth={2.5}
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    />

                    {salesCoords.map((p) => (
                        <circle
                            key={`dot-${p.date}`}
                            cx={p.x}
                            cy={p.y}
                            r={3}
                            className="fill-white stroke-teal-600 dark:fill-slate-900"
                            strokeWidth={2}
                        />
                    ))}

                    {salesCoords.map((p, index) =>
                        index % 2 === 0 || index === salesCoords.length - 1 ? (
                            <text
                                key={`lbl-${p.date}`}
                                x={p.x}
                                y={height - 6}
                                textAnchor="middle"
                                className="fill-slate-400 text-[10px] font-medium"
                            >
                                {p.label}
                            </text>
                        ) : null,
                    )}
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
                <thead className="border-b border-slate-100 bg-slate-50/70 text-[11px] font-semibold tracking-wider text-slate-500 uppercase dark:border-slate-800 dark:bg-slate-800/30 dark:text-slate-400">
                    <tr>
                        <th className="px-5 py-3 text-start">{t('Number')}</th>
                        <th className="px-5 py-3 text-start">{t('Customer')}</th>
                        <th className="px-5 py-3 text-start">{t('Status')}</th>
                        <th className="px-5 py-3 text-end">{t('Total')}</th>
                        <th className="px-5 py-3 text-end">{t('Balance')}</th>
                    </tr>
                </thead>
                <tbody className="divide-y divide-slate-100 dark:divide-slate-800/70">
                    {rows.map((row) => (
                        <tr
                            key={row.id}
                            className="transition-colors hover:bg-slate-50/80 dark:hover:bg-slate-800/40"
                        >
                            <td className="px-5 py-3.5 font-semibold">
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
                            <td className="px-5 py-3.5 text-slate-700 dark:text-slate-300">
                                {row.customer_name}
                            </td>
                            <td className="px-5 py-3.5">
                                <StatusBadge status={row.status} />
                            </td>
                            <td className="px-5 py-3.5 text-end text-slate-600 tabular-nums dark:text-slate-300">
                                {row.formatted_total}
                            </td>
                            <td className="px-5 py-3.5 text-end font-semibold text-slate-900 tabular-nums dark:text-white">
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
    converted_totals,
    currencies = [],
    currency = '',
    default_currency = '',
    trend,
    overdue,
    recent,
}: {
    kpis: Kpis;
    converted_totals?: {
        currency: string;
        today_sales_formatted: string;
        month_sales_formatted: string;
        collected_month_formatted: string;
        outstanding_formatted: string;
    };
    currencies?: string[];
    currency?: string;
    default_currency?: string;
    trend: TrendPoint[];
    overdue: InvoiceRow[];
    recent: InvoiceRow[];
}) {
    const { t } = useT();
    const switchCurrency = (code: string) => {
        router.get('/', code === default_currency ? {} : { currency: code }, {
            preserveScroll: true,
        });
    };

    const cards = [
        {
            label: t('Today sales'),
            value: kpis.today_sales_formatted,
            hint: `${kpis.today_count} ${t('invoices')}`,
            href: '/invoices',
            icon: TrendUpIcon,
            iconClass: 'bg-teal-50 text-teal-700 dark:bg-teal-950/60 dark:text-teal-300',
            danger: false,
        },
        {
            label: t('This month sales'),
            value: kpis.month_sales_formatted,
            hint: `${kpis.month_count} ${t('invoices')}`,
            href: '/reports?type=sales',
            icon: WalletIcon,
            iconClass: 'bg-sky-50 text-sky-700 dark:bg-sky-950/60 dark:text-sky-300',
            danger: false,
        },
        {
            label: t('Collected this month'),
            value: kpis.collected_month_formatted,
            hint: `${kpis.payment_count} ${t('payments')}`,
            href: '/reports?type=payments',
            icon: PaymentsIcon,
            iconClass: 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-300',
            danger: false,
        },
        {
            label: t('Outstanding'),
            value: kpis.outstanding_formatted,
            hint: `${kpis.overdue_count} ${t('overdue')}`,
            href: '/reports?type=open',
            icon: AlertIcon,
            iconClass:
                kpis.overdue_count > 0
                    ? 'bg-rose-50 text-rose-700 dark:bg-rose-950/60 dark:text-rose-300'
                    : 'bg-amber-50 text-amber-700 dark:bg-amber-950/60 dark:text-amber-300',
            danger: kpis.overdue_count > 0,
        },
    ];

    return (
        <AppShell>
            <Head title={t('Dashboard')} />
            <PageHeader
                title={t('Dashboard')}
                actions={
                    <div className="flex flex-wrap items-center gap-2">
                        {currencies.length > 1 && (
                            <div className="inline-flex rounded-lg border border-slate-200 bg-white p-0.5 dark:border-slate-800 dark:bg-slate-900">
                                {currencies.map((code) => (
                                    <button
                                        key={code}
                                        type="button"
                                        onClick={() => switchCurrency(code)}
                                        className={`rounded-md px-2.5 py-1 text-xs font-semibold transition-colors ${
                                            code === currency
                                                ? 'bg-teal-700 text-white'
                                                : 'text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white'
                                        }`}
                                    >
                                        {code}
                                    </button>
                                ))}
                            </div>
                        )}
                        <LinkButton href="/invoices/create">
                            <PlusIcon className="h-4 w-4" />
                            {t('New invoice')}
                        </LinkButton>
                    </div>
                }
            />

            {converted_totals && currencies.length > 1 && (
                <Card className="mb-5 border-teal-200/70 bg-teal-50/40 px-5 py-3.5 dark:border-teal-900/50 dark:bg-teal-950/20">
                    <div className="flex flex-wrap items-center justify-between gap-3 text-sm">
                        <span className="font-semibold text-teal-800 dark:text-teal-300">
                            {t('Converted total')} ({converted_totals.currency})
                        </span>
                        <div className="flex flex-wrap items-center gap-5 text-xs tabular-nums text-slate-700 dark:text-slate-300">
                            <span>
                                {t('Today sales')}:{' '}
                                <strong className="font-semibold text-slate-900 dark:text-white">
                                    {converted_totals.today_sales_formatted}
                                </strong>
                            </span>
                            <span>
                                {t('This month sales')}:{' '}
                                <strong className="font-semibold text-slate-900 dark:text-white">
                                    {converted_totals.month_sales_formatted}
                                </strong>
                            </span>
                            <span>
                                {t('Collected this month')}:{' '}
                                <strong className="font-semibold text-slate-900 dark:text-white">
                                    {converted_totals.collected_month_formatted}
                                </strong>
                            </span>
                            <span>
                                {t('Outstanding')}:{' '}
                                <strong className="font-semibold text-slate-900 dark:text-white">
                                    {converted_totals.outstanding_formatted}
                                </strong>
                            </span>
                        </div>
                    </div>
                </Card>
            )}

            <div className="mb-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                {cards.map((card) => {
                    const Icon = card.icon;
                    return (
                        <Link key={card.label} href={card.href} className="group block">
                            <Card className="p-5 transition-all hover:-translate-y-0.5 hover:border-teal-500/50 hover:shadow-md">
                                <div className="flex items-start justify-between gap-3">
                                    <div className="min-w-0">
                                        <p className="text-xs font-medium text-slate-500 dark:text-slate-400">
                                            {card.label}
                                        </p>
                                        <p className="mt-2 truncate text-2xl font-bold tracking-tight text-slate-900 tabular-nums dark:text-white">
                                            {card.value}
                                        </p>
                                    </div>
                                    <div
                                        className={`flex h-10 w-10 shrink-0 items-center justify-center rounded-xl transition-transform group-hover:scale-105 ${card.iconClass}`}
                                    >
                                        <Icon className="h-5 w-5" />
                                    </div>
                                </div>
                                <p
                                    className={`mt-3 text-xs ${
                                        card.danger
                                            ? 'font-semibold text-rose-600 dark:text-rose-400'
                                            : 'text-slate-500 dark:text-slate-400'
                                    }`}
                                >
                                    {card.hint}
                                </p>
                            </Card>
                        </Link>
                    );
                })}
            </div>

            <Card className="mb-6 p-6">
                <div className="mb-1 flex items-center justify-between">
                    <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                        {t('14-day sales & collections')}
                    </h2>
                    <Link
                        href="/reports"
                        className="text-xs font-semibold text-teal-700 hover:underline dark:text-teal-400"
                    >
                        {t('Reports')}
                    </Link>
                </div>
                <TrendChart data={trend} />
            </Card>

            <div className="grid gap-6 xl:grid-cols-2">
                <Card className="overflow-hidden">
                    <div className="flex items-center justify-between border-b border-slate-100 px-5 py-4 dark:border-slate-800/80">
                        <div className="flex items-center gap-2">
                            <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                                {t('Overdue invoices')}
                            </h2>
                            {overdue.length > 0 && (
                                <span className="rounded-full bg-rose-50 px-2 py-0.5 text-xs font-semibold text-rose-700 dark:bg-rose-950/60 dark:text-rose-300">
                                    {overdue.length}
                                </span>
                            )}
                        </div>
                        <Link
                            href="/invoices"
                            className="text-xs font-semibold text-teal-700 hover:underline dark:text-teal-400"
                        >
                            {t('All')}
                        </Link>
                    </div>
                    <InvoiceTable rows={overdue} />
                </Card>

                <Card className="overflow-hidden">
                    <div className="flex items-center justify-between border-b border-slate-100 px-5 py-4 dark:border-slate-800/80">
                        <div className="flex items-center gap-2">
                            <h2 className="text-base font-semibold text-slate-900 dark:text-white">
                                {t('Recent invoices')}
                            </h2>
                            {recent.length > 0 && (
                                <span className="rounded-full bg-slate-100 px-2 py-0.5 text-xs font-semibold text-slate-600 dark:bg-slate-800 dark:text-slate-300">
                                    {recent.length}
                                </span>
                            )}
                        </div>
                        <Link
                            href="/invoices"
                            className="text-xs font-semibold text-teal-700 hover:underline dark:text-teal-400"
                        >
                            {t('All')}
                        </Link>
                    </div>
                    <InvoiceTable rows={recent} />
                </Card>
            </div>
        </AppShell>
    );
}
