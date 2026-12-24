import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { AppShell } from '@/components/AppShell';
import {
    Button,
    Card,
    EmptyState,
    Input,
    LinkButton,
    PageHeader,
    Pagination,
    Select,
    SortableTh,
} from '@/components/ui';
import { useT } from '@/lib/i18n';
import type { Paginator } from '@/lib/types';

interface ProductRow {
    id: number;
    name: string;
    sku: string | null;
    type: 'product' | 'service';
    unit: string;
    price_formatted: string;
    active: boolean;
}

export default function ProductsIndex({
    products,
    filters,
}: {
    products: Paginator<ProductRow>;
    filters: { search: string; type: string; active: boolean | null; sort: string; dir: string };
}) {
    const { t } = useT();
    const [search, setSearch] = useState(filters.search ?? '');
    const [type, setType] = useState(filters.type ?? '');
    const [activeOnly, setActiveOnly] = useState(
        filters.active === true ? 'true' : filters.active === false ? 'false' : '',
    );

    const navigate = (overrides: Record<string, string | undefined> = {}) => {
        const params: Record<string, string> = {};
        const nextSearch = overrides.search ?? search;
        const nextType = overrides.type ?? type;
        const nextActive = overrides.active ?? activeOnly;
        const nextSort = overrides.sort ?? filters.sort;
        const nextDir = overrides.dir ?? filters.dir;
        if (nextSearch) params.search = nextSearch;
        if (nextType) params.type = nextType;
        if (nextActive) params.active = nextActive;
        if (nextSort) params.sort = nextSort;
        if (nextDir) params.dir = nextDir;
        router.get('/products', params, { preserveState: true, preserveScroll: true, replace: true });
    };

    const apply = (e: React.FormEvent) => {
        e.preventDefault();
        navigate();
    };

    const handleSort = (column: string) => {
        const nextDir = filters.sort === column && filters.dir === 'asc' ? 'desc' : 'asc';
        navigate({ sort: column, dir: nextDir });
    };

    return (
        <AppShell>
            <Head title={t('Products & Services')} />
            <PageHeader
                title={t('Products & Services')}
                actions={
                    <LinkButton href="/products/create">+ {t('New product')}</LinkButton>
                }
            />

            <Card className="mb-5 p-4">
                <form onSubmit={apply} className="grid gap-3 sm:grid-cols-4">
                    <Input
                        placeholder={t('Search')}
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                    />
                    <Select value={type} onChange={(e) => setType(e.target.value)}>
                        <option value="">{t('Type')}: {t('All')}</option>
                        <option value="product">{t('Product')}</option>
                        <option value="service">{t('Service')}</option>
                    </Select>
                    <Select value={activeOnly} onChange={(e) => setActiveOnly(e.target.value)}>
                        <option value="">{t('Status')}: {t('All')}</option>
                        <option value="true">{t('Active')}</option>
                        <option value="false">{t('Inactive')}</option>
                    </Select>
                    <div className="flex gap-2">
                        <Button type="submit" className="flex-1">
                            {t('Filter')}
                        </Button>
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={() => {
                                setSearch('');
                                setType('');
                                setActiveOnly('');
                                router.get('/products');
                            }}
                        >
                            {t('Clear')}
                        </Button>
                    </div>
                </form>
            </Card>

            <Card>
                {products.data.length === 0 ? (
                    <EmptyState />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-start text-sm">
                            <thead className="border-b border-slate-200 text-xs text-slate-500 uppercase dark:border-slate-800">
                                <tr>
                                    <SortableTh
                                        label={t('Name')}
                                        column="name"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('SKU')}
                                        column="sku"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Type')}
                                        column="type"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Unit')}
                                        column="unit"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <SortableTh
                                        label={t('Price')}
                                        column="price"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                        align="end"
                                    />
                                    <SortableTh
                                        label={t('Status')}
                                        column="active"
                                        sort={filters.sort}
                                        dir={filters.dir}
                                        onSort={handleSort}
                                    />
                                    <th className="px-4 py-3 text-end font-medium">{t('Actions')}</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                                {products.data.map((product) => (
                                    <tr key={product.id}>
                                        <td className="px-4 py-3 font-medium">
                                            <Link
                                                href={`/products/${product.id}/edit`}
                                                className="text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {product.name}
                                            </Link>
                                        </td>
                                        <td className="px-4 py-3 text-slate-500">
                                            {product.sku ?? '—'}
                                        </td>
                                        <td className="px-4 py-3">
                                            {product.type === 'product'
                                                ? t('Product')
                                                : t('Service')}
                                        </td>
                                        <td className="px-4 py-3">{product.unit}</td>
                                        <td className="px-4 py-3 text-end tabular-nums">
                                            {product.price_formatted}
                                        </td>
                                        <td className="px-4 py-3">
                                            <span
                                                className={`inline-flex rounded-full px-2.5 py-0.5 text-xs font-medium ${
                                                    product.active
                                                        ? 'bg-emerald-100 text-emerald-800 dark:bg-emerald-950 dark:text-emerald-300'
                                                        : 'bg-slate-200 text-slate-600 dark:bg-slate-800 dark:text-slate-400'
                                                }`}
                                            >
                                                {product.active ? t('Active') : t('Inactive')}
                                            </span>
                                        </td>
                                        <td className="px-4 py-3 text-end">
                                            <Link
                                                href={`/products/${product.id}/edit`}
                                                className="text-xs font-medium text-teal-700 hover:underline dark:text-teal-400"
                                            >
                                                {t('Edit')}
                                            </Link>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
                <Pagination paginator={products} />
            </Card>
        </AppShell>
    );
}
