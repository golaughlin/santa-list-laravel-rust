import { Form, Link } from '@inertiajs/react';

import ChildFields from '../../components/ChildFields';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="Add child">
            <h1 className="text-2xl font-semibold">Add a child</h1>

            <Form
                action="/children"
                method="post"
                className="flex flex-col gap-6 rounded-lg border border-stone-200 bg-white p-6 dark:border-stone-800 dark:bg-stone-900"
            >
                {({ errors, processing }) => (
                    <>
                        <ChildFields errors={errors} />

                        <div className="flex items-center gap-4">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800 disabled:opacity-50"
                            >
                                Add to the list
                            </button>
                            <Link href="/children" className="text-sm text-stone-500 hover:underline">
                                Cancel
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
