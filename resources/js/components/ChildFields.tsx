import { useState, type ReactNode } from 'react';

import countries from '../../data/countries.json';
import { genderLabels, type Child, type Gender } from '../types/child';

interface Props {
    child?: Child;
    errors: Partial<Record<string, string>>;
}

const inputClass =
    'w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-sm shadow-sm focus:border-red-600 focus:ring-1 focus:ring-red-600 focus:outline-none dark:border-stone-700 dark:bg-stone-900';

export default function ChildFields({ child, errors }: Props) {
    const [country, setCountry] = useState(child?.country ?? '');
    const regions = countries.find((option) => option.name === country)?.regions ?? [];

    return (
        <div className="flex flex-col gap-6">
            <fieldset className="grid gap-4 sm:grid-cols-2">
                <legend className="mb-2 text-sm font-semibold text-stone-500">Child</legend>

                <Field label="First name" name="first_name" error={errors.first_name}>
                    <input id="first_name" name="first_name" defaultValue={child?.first_name} className={inputClass} />
                </Field>

                <Field label="Last name" name="last_name" error={errors.last_name}>
                    <input id="last_name" name="last_name" defaultValue={child?.last_name} className={inputClass} />
                </Field>

                <Field label="Date of birth" name="date_of_birth" error={errors.date_of_birth}>
                    <input
                        id="date_of_birth"
                        name="date_of_birth"
                        type="date"
                        defaultValue={child?.date_of_birth}
                        className={inputClass}
                    />
                </Field>

                <Field label="Gender" name="gender" error={errors.gender}>
                    <select id="gender" name="gender" defaultValue={child?.gender ?? ''} className={inputClass}>
                        <option value="" disabled>
                            Choose…
                        </option>
                        {(Object.keys(genderLabels) as Gender[]).map((gender) => (
                            <option key={gender} value={gender}>
                                {genderLabels[gender]}
                            </option>
                        ))}
                    </select>
                </Field>
            </fieldset>

            <fieldset className="grid gap-4 sm:grid-cols-2">
                <legend className="mb-2 text-sm font-semibold text-stone-500">Address</legend>

                <div className="sm:col-span-2">
                    <Field label="Street address" name="street_address" error={errors.street_address}>
                        <input
                            id="street_address"
                            name="street_address"
                            defaultValue={child?.street_address}
                            className={inputClass}
                        />
                    </Field>
                </div>

                <Field label="Country" name="country" error={errors.country}>
                    <select
                        id="country"
                        name="country"
                        value={country}
                        onChange={(event) => setCountry(event.target.value)}
                        className={inputClass}
                    >
                        <option value="" disabled>
                            Choose a country…
                        </option>
                        {countries.map((option) => (
                            <option key={option.name} value={option.name}>
                                {option.name}
                            </option>
                        ))}
                    </select>
                </Field>

                <Field label="State or region (optional)" name="region" error={errors.region}>
                    <select
                        key={country}
                        id="region"
                        name="region"
                        defaultValue={country === child?.country ? (child.region ?? '') : ''}
                        disabled={regions.length === 0}
                        className={`${inputClass} disabled:opacity-50`}
                    >
                        <option value="">{country ? 'None' : 'Choose a country first'}</option>
                        {regions.map((region) => (
                            <option key={region} value={region}>
                                {region}
                            </option>
                        ))}
                    </select>
                </Field>

                <Field label="City" name="city" error={errors.city}>
                    <input id="city" name="city" defaultValue={child?.city} className={inputClass} />
                </Field>

                <Field label="Postal code (optional)" name="postal_code" error={errors.postal_code}>
                    <input
                        id="postal_code"
                        name="postal_code"
                        defaultValue={child?.postal_code ?? ''}
                        className={inputClass}
                    />
                </Field>
            </fieldset>

            <fieldset className="flex flex-col gap-2">
                <legend className="mb-2 text-sm font-semibold text-stone-500">Naughty or nice?</legend>

                <div className="flex gap-6">
                    {(['nice', 'naughty'] as const).map((standing) => (
                        <label key={standing} className="flex items-center gap-2 text-sm">
                            <input
                                type="radio"
                                name="standing"
                                value={standing}
                                defaultChecked={(child?.standing ?? 'nice') === standing}
                                className="accent-red-700"
                            />
                            {standing === 'nice' ? 'Nice' : 'Naughty'}
                        </label>
                    ))}
                </div>
                {errors.standing && <p className="text-sm text-red-600">{errors.standing}</p>}
            </fieldset>
        </div>
    );
}

function Field({ label, name, error, children }: { label: string; name: string; error?: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-1">
            <label htmlFor={name} className="text-sm font-medium">
                {label}
            </label>
            {children}
            {error && <p className="text-sm text-red-600">{error}</p>}
        </div>
    );
}
