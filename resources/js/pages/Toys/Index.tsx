import { Form, Link } from '@inertiajs/react';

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
                <p className="text-sm text-stone-500">Every toy in the catalogue, most wanted first.</p>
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
