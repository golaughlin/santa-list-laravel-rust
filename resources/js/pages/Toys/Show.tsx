import { Form, Link, router } from '@inertiajs/react';

import StandingBadge from '../../components/StandingBadge';
import AppLayout from '../../layouts/AppLayout';
import { fullName, type Child, type Present, type Toy } from '../../types/child';

interface Props {
    toy: Toy & { presents: (Present & { child: Child })[] };
}

export default function Show({ toy }: Props) {
    const remove = () => {
        if (confirm(`Delete ${toy.name}? It will be removed from every child's wish list.`)) {
            router.delete(`/toys/${toy.id}`);
        }
    };

    return (
        <AppLayout title={toy.name}>
            <div className="flex flex-wrap items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold">{toy.name}</h1>
                <button
                    type="button"
                    onClick={remove}
                    className="rounded-md border border-red-300 px-4 py-2 text-sm font-medium text-red-700 hover:bg-red-50 dark:border-red-800 dark:text-red-300 dark:hover:bg-red-950"
                >
                    Delete toy
                </button>
            </div>

            <Form
                action={`/toys/${toy.id}`}
                method="put"
                options={{ preserveScroll: true }}
                className="flex flex-col gap-3 rounded-lg border border-stone-200 bg-white p-6 sm:flex-row sm:items-start dark:border-stone-800 dark:bg-stone-900"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="flex grow flex-col gap-1">
                            <label htmlFor="name" className="text-sm font-medium">
                                Name
                            </label>
                            <input
                                id="name"
                                name="name"
                                defaultValue={toy.name}
                                className="rounded-md border border-stone-300 bg-white px-3 py-2 text-sm dark:border-stone-700 dark:bg-stone-900"
                            />
                            {errors.name && <p className="text-sm text-red-600">{errors.name}</p>}
                        </div>
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800 disabled:opacity-50 sm:mt-6"
                        >
                            Rename
                        </button>
                    </>
                )}
            </Form>

            <section className="flex flex-col gap-4 rounded-lg border border-stone-200 bg-white p-6 dark:border-stone-800 dark:bg-stone-900">
                <h2 className="text-lg font-semibold">
                    Wanted by {toy.presents.length} {toy.presents.length === 1 ? 'child' : 'children'}
                </h2>

                {toy.presents.length === 0 ? (
                    <p className="text-sm text-stone-500">No child has asked for this toy.</p>
                ) : (
                    <ul className="divide-y divide-stone-100 dark:divide-stone-800">
                        {toy.presents.map((present) => (
                            <li key={present.id} className="flex items-start justify-between gap-4 py-3">
                                <div>
                                    <Link
                                        href={`/children/${present.child.id}`}
                                        className="font-medium hover:underline"
                                    >
                                        {fullName(present.child)}
                                    </Link>
                                    {present.notes && <p className="text-sm text-stone-500">{present.notes}</p>}
                                </div>
                                <StandingBadge standing={present.child.standing} />
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AppLayout>
    );
}
