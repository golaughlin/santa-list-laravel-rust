import { Link } from '@inertiajs/react';

export type SortDirection = 'asc' | 'desc';

interface Props {
    label: string;
    href: string;
    active: boolean;
    direction: SortDirection;
}

export default function SortableHeader({ label, href, active, direction }: Props) {
    return (
        <th
            className="px-4 py-3 font-medium"
            aria-sort={active ? (direction === 'asc' ? 'ascending' : 'descending') : 'none'}
        >
            <Link
                href={href}
                preserveScroll
                className={`inline-flex items-center gap-1 hover:text-stone-900 dark:hover:text-stone-100 ${
                    active ? 'text-stone-900 dark:text-stone-100' : ''
                }`}
            >
                {label}
                <span aria-hidden="true" className={active ? '' : 'invisible'}>
                    {direction === 'asc' ? '▲' : '▼'}
                </span>
            </Link>
        </th>
    );
}
