import { useEffect, useMemo, useRef, useState } from 'react';

import { PlusIcon, SearchIcon } from '@/components/Icons';

export interface ComboboxOption {
    value: string;
    label: string;
    sublabel?: string;
    searchText?: string;
}

const MAX_VISIBLE = 50;

export function SearchableSelect({
    value,
    options,
    searchUrl,
    onChange,
    placeholder,
    searchPlaceholder,
    emptyLabel,
    clearLabel,
    quickAddLabel,
    onQuickAdd,
    className = '',
}: {
    value: string;
    options: ComboboxOption[];
    searchUrl?: string;
    onChange: (value: string) => void;
    placeholder: string;
    searchPlaceholder: string;
    emptyLabel: string;
    clearLabel?: string;
    quickAddLabel?: (query: string) => string;
    onQuickAdd?: (query: string) => void;
    className?: string;
}) {
    const containerRef = useRef<HTMLDivElement>(null);
    const inputRef = useRef<HTMLInputElement>(null);
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [highlight, setHighlight] = useState(0);

    const [picked, setPicked] = useState<ComboboxOption | null>(null);
    const [remote, setRemote] = useState<{ query: string; options: ComboboxOption[] } | null>(null);
    const selected = options.find((opt) => opt.value === value) ?? (picked?.value === value ? picked : null);

    useEffect(() => {
        if (!open || !searchUrl) return;
        const controller = new AbortController();
        const timer = window.setTimeout(async () => {
            try {
                const response = await fetch(`${searchUrl}?q=${encodeURIComponent(query)}`, {
                    signal: controller.signal,
                    headers: { Accept: 'application/json' },
                });
                if (!response.ok) return;
                const rows: { id: number; name: string; phone?: string | null }[] = await response.json();
                if (!controller.signal.aborted) {
                    setRemote({
                        query,
                        options: rows.map((row) => ({
                            value: String(row.id),
                            label: row.name,
                            sublabel: row.phone ?? undefined,
                        })),
                    });
                }
            } catch {
                // A canceled or failed lookup must not replace the current selection.
            }
        }, 200);
        return () => {
            window.clearTimeout(timer);
            controller.abort();
        };
    }, [open, query, searchUrl]);

    const filtered = useMemo(() => {
        if (searchUrl) return remote?.query === query ? remote.options : [];
        const term = query.trim().toLowerCase();
        if (!term) return options.slice(0, MAX_VISIBLE);
        const matches: ComboboxOption[] = [];
        for (const opt of options) {
            const hay = `${opt.label} ${opt.sublabel ?? ''} ${opt.searchText ?? ''}`.toLowerCase();
            if (hay.includes(term)) {
                matches.push(opt);
                if (matches.length >= MAX_VISIBLE) break;
            }
        }
        return matches;
    }, [options, query, remote, searchUrl]);

    const totalMatches = useMemo(() => {
        if (searchUrl) return filtered.length;
        const term = query.trim().toLowerCase();
        if (!term) return options.length;
        let count = 0;
        for (const opt of options) {
            const hay = `${opt.label} ${opt.sublabel ?? ''} ${opt.searchText ?? ''}`.toLowerCase();
            if (hay.includes(term)) count++;
        }
        return count;
    }, [options, query, filtered.length, searchUrl]);

    useEffect(() => {
        if (!open) return;
        const onClickOutside = (event: MouseEvent) => {
            if (containerRef.current && !containerRef.current.contains(event.target as Node)) {
                setOpen(false);
            }
        };
        document.addEventListener('mousedown', onClickOutside);
        return () => document.removeEventListener('mousedown', onClickOutside);
    }, [open]);

    useEffect(() => {
        if (open) {
            setHighlight(0);
            requestAnimationFrame(() => inputRef.current?.focus());
        } else {
            setQuery('');
        }
    }, [open]);

    const pick = (nextValue: string) => {
        setPicked(filtered.find((option) => option.value === nextValue) ?? null);
        onChange(nextValue);
        setOpen(false);
    };

    const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
        if (e.key === 'ArrowDown') {
            e.preventDefault();
            setHighlight((h) => Math.min(h + 1, Math.max(0, filtered.length - 1)));
        } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            setHighlight((h) => Math.max(0, h - 1));
        } else if (e.key === 'Enter') {
            e.preventDefault();
            if (filtered[highlight]) {
                pick(filtered[highlight].value);
            } else if (onQuickAdd && query.trim()) {
                setOpen(false);
                onQuickAdd(query.trim());
            }
        } else if (e.key === 'Escape') {
            e.preventDefault();
            setOpen(false);
        }
    };

    return (
        <div ref={containerRef} className={`relative ${className}`}>
            <button
                type="button"
                onClick={() => setOpen((prev) => !prev)}
                className="flex w-full items-center justify-between gap-2 rounded-xl border border-slate-200 bg-white px-3 py-2 text-start text-sm text-slate-900 shadow-2xs transition focus:border-teal-600 focus:ring-2 focus:ring-teal-600/20 focus:outline-none dark:border-slate-700 dark:bg-slate-950 dark:text-slate-100"
            >
                <span
                    className={`truncate ${
                        selected ? 'font-medium text-slate-900 dark:text-white' : 'text-slate-500 dark:text-slate-400'
                    }`}
                >
                    {selected ? selected.label : placeholder}
                </span>
                <span className="flex shrink-0 items-center gap-1.5 text-slate-400">
                    {value && clearLabel && (
                        <span
                            role="button"
                            tabIndex={0}
                            aria-label={clearLabel}
                            onClick={(e) => {
                                e.stopPropagation();
                                onChange('');
                            }}
                            onKeyDown={(e) => {
                                if (e.key === 'Enter' || e.key === ' ') {
                                    e.preventDefault();
                                    e.stopPropagation();
                                    onChange('');
                                }
                            }}
                            className="rounded px-1 text-xs hover:bg-slate-100 hover:text-slate-700 dark:hover:bg-slate-800 dark:hover:text-slate-200"
                        >
                            ×
                        </span>
                    )}
                    <svg
                        viewBox="0 0 20 20"
                        fill="currentColor"
                        className={`h-4 w-4 transition-transform ${open ? 'rotate-180' : ''}`}
                    >
                        <path
                            fillRule="evenodd"
                            d="M5.23 7.21a.75.75 0 011.06.02L10 11.168l3.71-3.938a.75.75 0 111.08 1.04l-4.25 4.5a.75.75 0 01-1.08 0l-4.25-4.5a.75.75 0 01.02-1.06z"
                            clipRule="evenodd"
                        />
                    </svg>
                </span>
            </button>

            {open && (
                <div className="absolute z-50 mt-1.5 w-full min-w-[260px] overflow-hidden rounded-xl border border-slate-200 bg-white shadow-xl dark:border-slate-700 dark:bg-slate-900">
                    <div className="border-b border-slate-100 p-2 dark:border-slate-800">
                        <div className="relative">
                            <SearchIcon className="pointer-events-none absolute start-2.5 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-400" />
                            <input
                                ref={inputRef}
                                type="text"
                                value={query}
                                onChange={(e) => {
                                    setQuery(e.target.value);
                                    setHighlight(0);
                                }}
                                onKeyDown={handleKeyDown}
                                placeholder={searchPlaceholder}
                                className="w-full rounded-lg border border-slate-200 bg-slate-50 py-1.5 ps-8 pe-3 text-sm text-slate-900 placeholder:text-slate-400 focus:border-teal-600 focus:bg-white focus:ring-2 focus:ring-teal-600/20 focus:outline-none dark:border-slate-700 dark:bg-slate-950 dark:text-white dark:focus:bg-slate-950"
                            />
                        </div>
                    </div>

                    <div className="max-h-60 overflow-y-auto py-1">
                        {filtered.length === 0 ? (
                            <p className="px-3 py-4 text-center text-xs text-slate-500 dark:text-slate-400">
                                {emptyLabel}
                            </p>
                        ) : (
                            filtered.map((opt, idx) => {
                                const isSelected = opt.value === value;
                                const isActive = idx === highlight;
                                return (
                                    <button
                                        key={opt.value}
                                        type="button"
                                        onMouseEnter={() => setHighlight(idx)}
                                        onClick={() => pick(opt.value)}
                                        className={`flex w-full items-center justify-between gap-2 px-3 py-2 text-start text-sm transition-colors ${
                                            isActive
                                                ? 'bg-teal-50 text-teal-900 dark:bg-teal-950/60 dark:text-teal-100'
                                                : 'text-slate-700 dark:text-slate-200'
                                        }`}
                                    >
                                        <span className="truncate font-medium">{opt.label}</span>
                                        <span className="flex shrink-0 items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                                            {opt.sublabel && <span className="tabular-nums">{opt.sublabel}</span>}
                                            {isSelected && (
                                                <span className="font-bold text-teal-600 dark:text-teal-400">✓</span>
                                            )}
                                        </span>
                                    </button>
                                );
                            })
                        )}
                        {totalMatches > filtered.length && (
                            <p className="border-t border-slate-100 px-3 py-1.5 text-center text-[11px] text-slate-400 dark:border-slate-800">
                                {filtered.length} / {totalMatches}
                            </p>
                        )}
                    </div>

                    {onQuickAdd && (
                        <div className="border-t border-slate-100 bg-slate-50/70 p-1.5 dark:border-slate-800 dark:bg-slate-800/40">
                            <button
                                type="button"
                                onClick={() => {
                                    const q = query.trim();
                                    setOpen(false);
                                    onQuickAdd(q);
                                }}
                                className="flex w-full items-center gap-1.5 rounded-lg px-2.5 py-2 text-start text-xs font-semibold text-teal-700 transition hover:bg-teal-50 dark:text-teal-300 dark:hover:bg-teal-950/60"
                            >
                                <PlusIcon className="h-3.5 w-3.5" />
                                <span>
                                    {quickAddLabel
                                        ? quickAddLabel(query.trim())
                                        : query.trim()
                                          ? `+ ${query.trim()}`
                                          : '+ Add new'}
                                </span>
                            </button>
                        </div>
                    )}
                </div>
            )}
        </div>
    );
}
