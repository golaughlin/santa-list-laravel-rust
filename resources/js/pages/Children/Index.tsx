import { Link } from '@inertiajs/react';

import StandingBadge from '../../components/StandingBadge';
import AppLayout from '../../layouts/AppLayout';
import { ageOf, fullName, type Child, type Standing } from '../../types/child';

type Sort = 'name' | 'age' | 'location' | 'presents';

type Direction = 'asc' | 'desc';

interface ListOptions {
    standing: Standing | null;
    sort: Sort;
    direction: Direction;
}

interface Props extends ListOptions {
    children: (Child & { presents_count: number })[];
}

const filters: { label: string; standing: Standing | null }[] = [
    { label: 'Everyone', standing: null },
    { label: 'Nice', standing: 'nice' },
    { label: 'Naughty', standing: 'naughty' },
];

function listUrl({ standing, sort, direction }: ListOptions): string {
    const params = new URLSearchParams();

    if (standing) params.set('standing', standing);
    if (sort !== 'name') params.set('sort', sort);
    if (direction !== 'asc') params.set('direction', direction);

    const query = params.toString();

    return query ? `/children?${query}` : '/children';
}

export default function Index({ children, standing, sort, direction }: Props) {
    const current = { standing, sort, direction };

    return (
        <AppLayout title="Children">
            <div className="flex flex-wrap items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold">Children</h1>
                <Link
                    href="/children/create"
                    className="rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800"
                >
                    Add child
                </Link>
            </div>

            <nav className="flex gap-2">
                {filters.map((filter) => (
                    <Link
                        key={filter.label}
                        href={listUrl({ ...current, standing: filter.standing })}
                        className={`rounded-full px-3 py-1 text-sm ${
                            filter.standing === standing
                                ? 'bg-stone-900 text-white dark:bg-stone-100 dark:text-stone-900'
                                : 'bg-stone-200 text-stone-700 hover:bg-stone-300 dark:bg-stone-800 dark:text-stone-200'
                        }`}
                    >
                        {filter.label}
                    </Link>
                ))}
            </nav>

            {children.length === 0 ? (
                <p className="rounded-lg border border-dashed border-stone-300 p-8 text-center text-sm text-stone-500 dark:border-stone-700">
                    No children on this list yet.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-stone-200 bg-white dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 text-stone-500 dark:border-stone-800">
                            <tr>
                                <SortableHeader label="Name" column="name" current={current} />
                                <SortableHeader label="Age" column="age" current={current} />
                                <SortableHeader label="Location" column="location" current={current} />
                                <SortableHeader label="Presents" column="presents" current={current} />
                                <th className="px-4 py-3 font-medium">Standing</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-stone-100 dark:divide-stone-800">
                            {children.map((child) => (
                                <tr key={child.id} className="hover:bg-stone-50 dark:hover:bg-stone-800/50">
                                    <td className="px-4 py-3 font-medium">
                                        <Link href={`/children/${child.id}`} className="hover:underline">
                                            {fullName(child)}
                                        </Link>
                                    </td>
                                    <td className="px-4 py-3">{ageOf(child)}</td>
                                    <td className="px-4 py-3">
                                        {child.city}, {child.country}
                                    </td>
                                    <td className="px-4 py-3">{child.presents_count}</td>
                                    <td className="px-4 py-3">
                                        <StandingBadge standing={child.standing} />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}

function SortableHeader({ label, column, current }: { label: string; column: Sort; current: ListOptions }) {
    const active = current.sort === column;
    const direction: Direction = active && current.direction === 'asc' ? 'desc' : 'asc';

    return (
        <th
            className="px-4 py-3 font-medium"
            aria-sort={active ? (current.direction === 'asc' ? 'ascending' : 'descending') : 'none'}
        >
            <Link
                href={listUrl({ ...current, sort: column, direction })}
                preserveScroll
                className={`inline-flex items-center gap-1 hover:text-stone-900 dark:hover:text-stone-100 ${
                    active ? 'text-stone-900 dark:text-stone-100' : ''
                }`}
            >
                {label}
                <span aria-hidden="true" className={active ? '' : 'invisible'}>
                    {current.direction === 'asc' ? '▲' : '▼'}
                </span>
            </Link>
        </th>
    );
}
