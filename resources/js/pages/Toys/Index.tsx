import { Form, Link } from '@inertiajs/react';

import SortableHeader, { type SortDirection } from '../../components/SortableHeader';
import AppLayout from '../../layouts/AppLayout';
import type { Toy } from '../../types/child';

type Sort = 'wanted' | 'name';

interface ListOptions {
    sort: Sort;
    direction: SortDirection;
}

interface Props extends ListOptions {
    toys: (Toy & { presents_count: number })[];
}

const firstDirection: Record<Sort, SortDirection> = { wanted: 'desc', name: 'asc' };

function listUrl({ sort, direction }: ListOptions): string {
    const params = new URLSearchParams();

    if (sort !== 'wanted') params.set('sort', sort);
    if (direction !== 'desc') params.set('direction', direction);

    const query = params.toString();

    return query ? `/toys?${query}` : '/toys';
}

export default function Index({ toys, sort, direction }: Props) {
    const current = { sort, direction };

    return (
        <AppLayout title="Toys">
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">Toys</h1>
                <p className="text-sm text-stone-500">Every toy in the catalogue. Click a column to sort it.</p>
            </div>

            <Form
                action="/toys"
                method="post"
                resetOnSuccess
                options={{ preserveScroll: true }}
                className="flex flex-col gap-3 rounded-lg border border-stone-200 bg-white p-6 sm:flex-row sm:items-start dark:border-stone-800 dark:bg-stone-900"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="flex grow flex-col gap-1">
                            <label htmlFor="name" className="text-sm font-medium">
                                New toy
                            </label>
                            <input
                                id="name"
                                name="name"
                                placeholder="e.g. Rocking horse"
                                className="rounded-md border border-stone-300 bg-white px-3 py-2 text-sm dark:border-stone-700 dark:bg-stone-900"
                            />
                            {errors.name && <p className="text-sm text-red-600">{errors.name}</p>}
                        </div>
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800 disabled:opacity-50 sm:mt-6"
                        >
                            Add toy
                        </button>
                    </>
                )}
            </Form>

            {toys.length === 0 ? (
                <p className="rounded-lg border border-dashed border-stone-300 p-8 text-center text-sm text-stone-500 dark:border-stone-700">
                    No toys in the catalogue yet.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-stone-200 bg-white dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 text-stone-500 dark:border-stone-800">
                            <tr>
                                <ToyHeader label="Toy" column="name" current={current} />
                                <ToyHeader label="Children who want it" column="wanted" current={current} />
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-stone-100 dark:divide-stone-800">
                            {toys.map((toy) => (
                                <tr key={toy.id} className="hover:bg-stone-50 dark:hover:bg-stone-800/50">
                                    <td className="px-4 py-3 font-medium">
                                        <Link href={`/toys/${toy.id}`} className="hover:underline">
                                            {toy.name}
                                        </Link>
                                    </td>
                                    <td className="px-4 py-3">{toy.presents_count}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}

function ToyHeader({ label, column, current }: { label: string; column: Sort; current: ListOptions }) {
    const active = current.sort === column;
    const flipped: SortDirection = current.direction === 'asc' ? 'desc' : 'asc';
    const next = active ? flipped : firstDirection[column];

    return (
        <SortableHeader
            label={label}
            href={listUrl({ sort: column, direction: next })}
            active={active}
            direction={current.direction}
        />
    );
}
