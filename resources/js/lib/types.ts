export type Locale = 'en' | 'ar';
export type Dir = 'ltr' | 'rtl';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    is_owner: boolean;
    roles: string[];
    permissions: string[];
}

export interface SharedProps {
    name: string;
    status: string | null;
    locale: Locale;
    dir: Dir;
    auth: {
        user: AuthUser | null;
    };
    [key: string]: unknown;
}

export interface PaginatorLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    prev_page_url: string | null;
    next_page_url: string | null;
    links?: PaginatorLink[];
}

export interface CustomerOption {
    id: number;
    name: string;
    email?: string | null;
    phone?: string | null;
    tax_id?: string | null;
    address?: string | null;
    notes?: string | null;
}

export interface CurrencyOption {
    id?: number;
    code: string;
    name: string;
    symbol: string;
    precision: number;
    exchange_rate?: number;
    active?: boolean;
    is_default?: boolean;
    invoice_count?: number;
    product_count?: number;
}

export interface ProductOption {
    id: number;
    name: string;
    sku?: string | null;
    unit: string;
    type: 'product' | 'service';
    price: number;
    currency?: string;
    price_decimal: string;
    price_formatted: string;
}

export interface RoleItem {
    id: number;
    name: string;
    guard_name?: string;
}

export interface PermissionOption {
    id: number;
    name: string;
    label: string;
}

export interface PermissionGroup {
    key: string;
    label: string;
    category: 'resource' | 'page' | (string & {});
    permissions: PermissionOption[];
}

export type InvoiceStatus = 'draft' | 'unpaid' | 'partial' | 'paid' | 'overdue' | 'cancelled';
