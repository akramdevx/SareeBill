import { Link } from '@inertiajs/react';
import type {
    ButtonHTMLAttributes,
    InputHTMLAttributes,
    ReactNode,
    SelectHTMLAttributes,
    TextareaHTMLAttributes,
} from 'react';

import { useT } from '@/lib/i18n';
import type { Paginator } from '@/lib/types';

export function PageHeader({
    title,
    subtitle,
    actions,
}: {
    title: string;
    subtitle?: string;
    actions?: ReactNode;
}) {
    return (
        <div className="mb-6 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <div>
                <h1 className="text-2xl font-semibold tracking-tight text-slate-900 dark:text-white">
                    {title}
                </h1>
                {subtitle && (
                    <p className="mt-1 text-sm text-slate-500 dark:text-slate-400">{subtitle}</p>
                )}
            </div>
            {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
        </div>
    );
}

export function Card({ children, className = '' }: { children: ReactNode; className?: string }) {
    return (
        <div
            className={`rounded-xl border border-slate-200 bg-white shadow-xs dark:border-slate-800 dark:bg-slate-900 ${className}`}
        >
            {children}
        </div>
    );
}

type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost';

const BUTTON_STYLES: Record<ButtonVariant, string> = {
    primary:
        'bg-teal-700 text-white hover:bg-teal-800 focus-visible:ring-teal-600 dark:bg-teal-600 dark:hover:bg-teal-500',
    secondary:
        'border border-slate-300 bg-white text-slate-700 hover:bg-slate-50 focus-visible:ring-slate-400 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200 dark:hover:bg-slate-800',
    danger: 'bg-rose-600 text-white hover:bg-rose-700 focus-visible:ring-rose-500',
    ghost: 'text-slate-700 hover:bg-slate-100 focus-visible:ring-slate-400 dark:text-slate-300 dark:hover:bg-slate-800',
};

export function Button({
    variant = 'primary',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: ButtonVariant }) {
    return (
        <button
            {...props}
            className={`inline-flex items-center justify-center gap-1.5 rounded-lg px-4 py-2 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50 ${BUTTON_STYLES[variant]} ${className}`}
        />
    );
}

export function LinkButton({
    href,
    variant = 'primary',
    className = '',
    children,
}: {
    href: string;
    variant?: ButtonVariant;
    className?: string;
    children: ReactNode;
}) {
    return (
        <Link
            href={href}
            className={`inline-flex items-center justify-center gap-1.5 rounded-lg px-4 py-2 text-sm font-medium transition-colors focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none ${BUTTON_STYLES[variant]} ${className}`}
        >
            {children}
        </Link>
    );
}

export function Field({
    label,
    error,
    hint,
    children,
    className = '',
}: {
    label: string;
    error?: string;
    hint?: string;
    children: ReactNode;
    className?: string;
}) {
    return (
        <div className={className}>
            <label className="mb-1.5 block text-sm font-medium text-slate-700 dark:text-slate-300">
                {label}
            </label>
            {children}
            {hint && !error && (
                <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">{hint}</p>
            )}
            {error && <p className="mt-1 text-xs text-rose-600 dark:text-rose-400">{error}</p>}
        </div>
    );
}

const INPUT_BASE =
    'block w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 shadow-2xs transition-colors placeholder:text-slate-400 focus:border-teal-600 focus:ring-2 focus:ring-teal-600/20 focus:outline-none disabled:bg-slate-100 disabled:text-slate-500 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100 dark:placeholder:text-slate-500 dark:focus:border-teal-500 dark:disabled:bg-slate-800';

export function Input({ className = '', ...props }: InputHTMLAttributes<HTMLInputElement>) {
    return <input {...props} className={`${INPUT_BASE} ${className}`} />;
}

export function Select({ className = '', ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
    return <select {...props} className={`${INPUT_BASE} ${className}`} />;
}

export function Textarea({
    className = '',
    rows = 3,
    ...props
}: TextareaHTMLAttributes<HTMLTextAreaElement>) {
    return <textarea {...props} rows={rows} className={`${INPUT_BASE} ${className}`} />;
}

const STATUS_STYLES: Record<string, string> = {
    draft: 'bg-slate-100 text-slate-700 dark:bg-slate-800 dark:text-slate-300',
    unpaid: 'bg-amber-100 text-amber-800 dark:bg-amber-950 dark:text-amber-300',
    partial: 'bg-sky-100 text-sky-800 dark:bg-sky-950 dark:text-sky-300',
    paid: 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-300',
    overdue: 'bg-rose-100 text-rose-800 dark:bg-rose-950 dark:text-rose-300',
    cancelled: 'bg-zinc-200 text-zinc-700 dark:bg-zinc-800 dark:text-zinc-300',
    reversed: 'bg-rose-100 text-rose-800 dark:bg-rose-950 dark:text-rose-300',
};

const STATUS_LABELS: Record<string, string> = {
    draft: 'Draft',
    unpaid: 'Unpaid',
    partial: 'Partial',
    paid: 'Paid',
    overdue: 'Overdue',
    cancelled: 'Cancelled',
    reversed: 'Reversed',
};

export function StatusBadge({ status }: { status: string }) {
    const { t } = useT();
    const style = STATUS_STYLES[status] ?? STATUS_STYLES.draft;
    const label = STATUS_LABELS[status] ?? status;
    return (
        <span className={`inline-flex rounded-full px-2.5 py-0.5 text-xs font-medium ${style}`}>
            {t(label)}
        </span>
    );
}

export function EmptyState({ message }: { message?: string }) {
    const { t } = useT();
    return (
        <div className="px-4 py-12 text-center text-sm text-slate-500 dark:text-slate-400">
            {message ?? t('No records found.')}
        </div>
    );
}

export function Pagination<T>({ paginator }: { paginator: Paginator<T> }) {
    const { t } = useT();
    if (paginator.last_page <= 1) return null;

    return (
        <div className="flex items-center justify-between border-t border-slate-200 px-4 py-3 text-sm dark:border-slate-800">
            <span className="text-slate-500 dark:text-slate-400">
                {t('Page')} {paginator.current_page} {t('of')} {paginator.last_page}
            </span>
            <div className="flex items-center gap-2">
                {paginator.prev_page_url ? (
                    <Link
                        href={paginator.prev_page_url}
                        className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
                    >
                        {t('Previous')}
                    </Link>
                ) : (
                    <span className="rounded-lg border border-slate-200 px-3 py-1.5 text-xs text-slate-400 dark:border-slate-800 dark:text-slate-600">
                        {t('Previous')}
                    </span>
                )}
                {paginator.next_page_url ? (
                    <Link
                        href={paginator.next_page_url}
                        className="rounded-lg border border-slate-300 px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50 dark:border-slate-700 dark:text-slate-300 dark:hover:bg-slate-800"
                    >
                        {t('Next')}
                    </Link>
                ) : (
                    <span className="rounded-lg border border-slate-200 px-3 py-1.5 text-xs text-slate-400 dark:border-slate-800 dark:text-slate-600">
                        {t('Next')}
                    </span>
                )}
            </div>
        </div>
    );
}

export function Modal({
    open,
    title,
    onClose,
    children,
}: {
    open: boolean;
    title: string;
    onClose: () => void;
    children: ReactNode;
}) {
    if (!open) return null;

    return (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
            <button
                type="button"
                aria-label="Close"
                onClick={onClose}
                className="fixed inset-0 bg-slate-950/50"
            />
            <div className="relative z-10 w-full max-w-md rounded-xl border border-slate-200 bg-white p-6 shadow-xl dark:border-slate-800 dark:bg-slate-900">
                <h2 className="mb-4 text-lg font-semibold text-slate-900 dark:text-white">
                    {title}
                </h2>
                {children}
            </div>
        </div>
    );
}
