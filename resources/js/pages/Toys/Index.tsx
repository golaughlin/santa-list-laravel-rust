import { Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import type { Toy } from '../../types/child';

interface Props {
    toys: (Toy & { presents_count: number })[];
}

export default function Index({ toys }: Props) {
    return (
        <AppLayout title="Toys">
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">Toys</h1>
                <p className="text-sm text-stone-500">
                    Every toy on a wish list, most wanted first. Add toys from a child&apos;s page.
                </p>
            </div>

            {toys.length === 0 ? (
                <p className="rounded-lg border border-dashed border-stone-300 p-8 text-center text-sm text-stone-500 dark:border-stone-700">
                    No toys in the catalogue yet.
                </p>
            ) : (
                <div className="overflow-x-auto rounded-lg border border-stone-200 bg-white dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 text-stone-500 dark:border-stone-800">
                            <tr>
                                <th className="px-4 py-3 font-medium">Toy</th>
                                <th className="px-4 py-3 font-medium">Children who want it</th>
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
